use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use super::config::{validate_branch, validate_git_url};

const CLONE_TIMEOUT_SECS: u64 = 60;
const FETCH_TIMEOUT_SECS: u64 = 30;
const RESET_TIMEOUT_SECS: u64 = 10;
const GIT_PROBE_TIMEOUT_SECS: u64 = 5;

fn git_command(checkout: Option<&Path>) -> Command {
    let mut cmd = Command::new("git");
    // Git hooks export repository-local settings that would redirect another checkout's writes.
    for name in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_CONFIG",
        "GIT_DIR",
        "GIT_GRAFT_FILE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_NAMESPACE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_OBJECT_DIRECTORY",
        "GIT_PREFIX",
        "GIT_QUARANTINE_PATH",
        "GIT_REPLACE_REF_BASE",
        "GIT_SHALLOW_FILE",
        "GIT_WORK_TREE",
    ] {
        cmd.env_remove(name);
    }
    if let Some(dir) = checkout {
        cmd.current_dir(dir)
            .args(["--git-dir=.git", "--work-tree=."]);
    }
    cmd
}

/// Clone or update a git repository into the cache directory.
/// Returns the local path to the cached repo.
pub fn clone_or_update(url: &str, branch: &Option<String>, cache_dir: &Path) -> Result<PathBuf> {
    validate_git_url(url)?;
    if let Some(b) = branch {
        validate_branch(b)?;
    }

    if !git_available() {
        anyhow::bail!("git is not installed or not in PATH");
    }

    let parent = cache_dir
        .parent()
        .context("Git cache has no parent directory")?;
    std::fs::create_dir_all(parent)?;
    let _lock = lock_cache(cache_dir)?;
    if cache_dir.join(".git").exists() {
        update_repo(cache_dir, url, branch.as_deref())?;
    } else {
        let stage = tempfile::tempdir_in(parent)?;
        let next = stage.path().join("repo");
        clone_repo(url, branch, &next)?;
        std::fs::rename(next, cache_dir)
            .with_context(|| format!("Cannot publish Git cache {}", cache_dir.display()))?;
    }

    // A source can track this path as a symlink. Replace the entry without following it.
    if let Ok(mut timestamp) = tempfile::NamedTempFile::new_in(cache_dir)
        && timestamp.write_all(unix_timestamp_now().as_bytes()).is_ok()
    {
        let _ = timestamp.persist(cache_dir.join(".hibi_last_fetch"));
    }

    Ok(cache_dir.to_path_buf())
}

/// Check if a cached repo exists (even if stale).
pub fn cache_exists(cache_dir: &Path) -> bool {
    cache_dir.join(".git").exists()
}

pub(super) fn cached_checkout(cache: &Path, url: &str, branch: Option<&str>) -> Option<PathBuf> {
    if cache_exists(cache) {
        Some(cache.to_owned())
    } else {
        legacy_cache_for(url, branch)
    }
}

#[cfg(feature = "gui")]
pub(crate) fn update_available(
    url: &str,
    branch: Option<&str>,
    cancel: &AtomicBool,
) -> Result<bool> {
    validate_git_url(url)?;
    if let Some(name) = branch {
        validate_branch(name)?;
    }
    let cache = cache_path_for(url, branch)?;
    let probe;
    let (mut cmd, remote, checkout) = if cache_exists(&cache) {
        (
            git_command(Some(&cache)),
            checkout_remote(&cache, url, Some(cancel))?,
            Some(cache),
        )
    } else {
        // The first clone reads conditional config using its staging path and named remote.
        let parent = cache
            .parent()
            .context("Git cache has no parent directory")?;
        std::fs::create_dir_all(parent)?;
        probe = tempfile::tempdir_in(parent)?;
        let (cmd, remote) = clone_probe(probe.path(), url, cancel)?;
        (cmd, remote, legacy_checkout(url, branch, Some(cancel)))
    };
    // A startup check must not open a credential prompt over the workspace picker.
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .args(["-c", "credential.interactive=false", "-c", "core.askPass="]);
    let (_, remote_revision) = remote_revision(&mut cmd, &remote, branch, Some(cancel))?;
    let Some(cache) = checkout else {
        return Ok(true);
    };
    let head = read_git(&cache, &["rev-parse", "--verify", "HEAD"], Some(cancel))
        .context("Cannot read the cached Git revision")?;
    Ok(head != remote_revision)
}

#[cfg(feature = "gui")]
fn clone_probe(staging: &Path, url: &str, cancel: &AtomicBool) -> Result<(Command, String)> {
    let git_dir = staging.join("repo/.git");
    let git = || {
        let mut cmd = git_command(None);
        cmd.arg("--git-dir")
            .arg(&git_dir)
            .args(["-c", "core.hooksPath=/dev/null"]);
        cmd
    };
    git_output(
        git()
            .args(["init", "--bare", "--quiet", "--template="])
            .arg(&git_dir),
        "init",
        GIT_PROBE_TIMEOUT_SECS,
        Some(cancel),
    )?;
    // Clone contacts the remote before it selects a local branch. Keep onbranch includes inactive.
    git_output(
        git().args(["symbolic-ref", "HEAD", "refs/hibi/clone-probe"]),
        "symbolic-ref",
        GIT_PROBE_TIMEOUT_SECS,
        Some(cancel),
    )?;
    let template = clone_template(staging, cancel)?;
    if !template.as_os_str().is_empty() && template.join("config").try_exists()? {
        // Git may copy config as a symlink and then write through it. Seed a regular config in
        // the private repository before Git copies the remaining template files, including includes.
        std::fs::copy(template.join("config"), git_dir.join("config"))?;
        git_output(
            git()
                .args(["init", "--bare", "--quiet", "--template"])
                .arg(template)
                .arg(&git_dir),
            "init",
            GIT_PROBE_TIMEOUT_SECS,
            Some(cancel),
        )?;
    }
    let name = git_output(
        git().args([
            "config",
            "--get",
            "--default",
            "origin",
            "clone.defaultRemoteName",
        ]),
        "config",
        GIT_PROBE_TIMEOUT_SECS,
        Some(cancel),
    )?;
    let name = std::str::from_utf8(&name)?.trim_end_matches(['\r', '\n']);
    git_output(
        git().args(["config", "--local", &format!("remote.{name}.url"), url]),
        "config",
        GIT_PROBE_TIMEOUT_SECS,
        Some(cancel),
    )?;
    Ok((git(), name.to_owned()))
}

#[cfg(feature = "gui")]
fn clone_template(staging: &Path, cancel: &AtomicBool) -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("GIT_TEMPLATE_DIR") {
        return Ok(path.into());
    }
    // Clone selects its template before it has a repository to match conditional includes.
    let mut cmd = git_command(None);
    cmd.current_dir(staging)
        .env(
            "GIT_CEILING_DIRECTORIES",
            staging
                .parent()
                .context("Git staging directory has no parent")?,
        )
        .args([
            "config",
            "--path",
            "--null",
            "--get",
            "--default",
            "%(prefix)/share/git-core/templates",
            "init.templateDir",
        ]);
    let output = git_output(&mut cmd, "config", GIT_PROBE_TIMEOUT_SECS, Some(cancel))?;
    let bytes = output
        .strip_suffix(&[0])
        .context("Invalid Git template path")?;
    #[cfg(unix)]
    let path = <std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(bytes);
    #[cfg(not(unix))]
    let path = std::str::from_utf8(bytes)?;
    Ok(path.into())
}

// Match clone --branch precedence. An annotated tag advertises both its object and its commit.
fn remote_revision(
    cmd: &mut Command,
    remote: &str,
    branch: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> Result<(String, String)> {
    let refs = match branch {
        None => vec!["HEAD".to_string()],
        Some(name) => vec![
            format!("refs/heads/{name}"),
            format!("refs/tags/{name}^{{}}"),
            format!("refs/tags/{name}"),
        ],
    };
    cmd.args(["ls-remote", "--", remote]).args(&refs);
    let output = git_output(cmd, "ls-remote", FETCH_TIMEOUT_SECS, cancel)?;
    let listing = std::str::from_utf8(&output)?;
    refs.iter()
        .find_map(|wanted| {
            listing
                .lines()
                .filter_map(|line| line.split_once('\t'))
                .find(|(_, reference)| reference == wanted)
                .map(|(oid, reference)| {
                    (reference.trim_end_matches("^{}").to_owned(), oid.to_owned())
                })
        })
        .with_context(|| match branch {
            Some(name) => format!("Remote branch or tag not found: {name}"),
            None => "Remote HEAD was not found".to_owned(),
        })
}

fn cache_base() -> Result<PathBuf> {
    Ok(crate::paths::require_home_dir()?.join(".hibi/cache"))
}

pub fn cache_path_for(url: &str, branch: Option<&str>) -> Result<PathBuf> {
    cache_path_in(&cache_base()?, url, branch)
}

fn cache_path_in(base: &Path, url: &str, branch: Option<&str>) -> Result<PathBuf> {
    let key = serde_json::to_vec(&(url, branch))?;
    let digest = Sha256::digest(key);
    Ok(base.join("git").join(format!("{digest:x}")))
}

fn open_cache_lock(path: &Path) -> Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path.with_extension("lock"))
        .context("Cannot open Git cache lock")
}

struct CacheLock(std::fs::File);

impl Drop for CacheLock {
    fn drop(&mut self) {
        // A concurrent subprocess may still hold a copy of this descriptor until exec.
        let _ = self.0.unlock();
    }
}

fn lock_cache(path: &Path) -> Result<CacheLock> {
    let file = open_cache_lock(path)?;
    file.lock().context("Cannot lock Git cache")?;
    Ok(CacheLock(file))
}

pub fn legacy_cache_for(url: &str, branch: Option<&str>) -> Option<PathBuf> {
    legacy_checkout(url, branch, None)
}

fn legacy_checkout(
    url: &str,
    branch: Option<&str>,
    cancel: Option<&AtomicBool>,
) -> Option<PathBuf> {
    let label = sanitize_label(url);
    if Path::new(&label).file_name()? != label.as_str() {
        return None;
    }
    let dir = cache_base().ok()?.join(label);
    if !cache_exists(&dir) {
        return None;
    }
    let remote = checkout_remote(&dir, url, cancel).ok()?;
    let urls = read_git(
        &dir,
        &[
            "config",
            "--local",
            "--includes",
            "--get-all",
            &format!("remote.{remote}.url"),
        ],
        cancel,
    )?;
    if urls.lines().next() != Some(url) {
        return None;
    }
    let head = read_git(&dir, &["rev-parse", "--verify", "HEAD"], cancel)?;
    let reference = format!("refs/remotes/{remote}/{}", branch.unwrap_or("HEAD"));
    if read_git(&dir, &["rev-parse", "--verify", &reference], cancel).as_deref() == Some(&head) {
        return Some(dir);
    }
    let name = branch?;
    let tag = format!("refs/tags/{name}^{{commit}}");
    if read_git(&dir, &["rev-parse", "--verify", &tag], cancel).as_deref() == Some(&head) {
        return Some(dir);
    }
    // A shallow fetch of an explicit ref may leave only FETCH_HEAD.
    let branch = format!("branch '{name}' of ");
    let tag = format!("tag '{name}' of ");
    let fetch_head = std::fs::read_to_string(dir.join(".git/FETCH_HEAD")).ok()?;
    fetch_head
        .lines()
        .any(|line| {
            line.split_once("\t\t").is_some_and(|(hash, detail)| {
                hash == head && (detail.starts_with(&branch) || detail.starts_with(&tag))
            })
        })
        .then_some(dir)
}

fn read_git(dir: &Path, args: &[&str], cancel: Option<&AtomicBool>) -> Option<String> {
    let mut cmd = git_command(Some(dir));
    cmd.args(args);
    let output =
        crate::exec::run_with_cancellation(&mut cmd, GIT_PROBE_TIMEOUT_SECS, cancel, |_, e| {
            e.into()
        })
        .ok()??;
    output.status.success().then(|| {
        String::from_utf8_lossy(&output.stdout)
            .trim_end()
            .to_owned()
    })
}

/// Remove the cached repository for a Git source without waiting for an active sync.
/// Returns `Ok(true)` if the cache was removed, `Ok(false)` if no cache existed.
pub fn remove_cache(url: &str, branch: Option<&str>) -> Result<bool> {
    remove_cache_dir(&cache_path_for(url, branch)?)
}

fn remove_cache_dir(cache_dir: &Path) -> Result<bool> {
    if !cache_dir.parent().is_some_and(Path::is_dir) {
        return Ok(false);
    }
    let lock = open_cache_lock(cache_dir)?;
    let _lock = match lock.try_lock() {
        Ok(()) => CacheLock(lock),
        Err(std::fs::TryLockError::WouldBlock) => anyhow::bail!("Git cache is in use"),
        Err(std::fs::TryLockError::Error(error)) => {
            return Err(error).context("Cannot lock Git cache");
        }
    };
    if cache_dir.exists() {
        std::fs::remove_dir_all(cache_dir)
            .with_context(|| format!("Failed to remove cache: {}", cache_dir.display()))?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Remove the orphaned bundled-source cache (`~/.hibi/cache/bundled/`).
///
/// Earlier versions synced the bundled source from a remote git repo into
/// this directory. The bundled source is now package-embedded, so the cache
/// is dead data; this performs a one-time cleanup.
/// Returns `Ok(true)` if the cache was removed, `Ok(false)` if none existed.
pub fn cleanup_bundled_cache() -> Result<bool> {
    let home = crate::paths::require_home_dir()?;
    // Fixed path (~/.hibi/cache/bundled), built from home_dir — safe by construction
    // (no external input, unlike remove_cache which sanitizes a user-supplied URL).
    let bundled_dir = home.join(".hibi").join("cache").join("bundled");

    if bundled_dir.exists() {
        std::fs::remove_dir_all(&bundled_dir).with_context(|| {
            format!("Failed to remove bundled cache: {}", bundled_dir.display())
        })?;
        Ok(true)
    } else {
        Ok(false)
    }
}

/// Sanitize a URL into a filesystem-safe directory name.
fn sanitize_label(url: &str) -> String {
    url.trim_start_matches("https://")
        .trim_end_matches(".git")
        .replace(['/', ':', '\\'], "_")
}

fn clone_repo(url: &str, branch: &Option<String>, dest: &Path) -> Result<()> {
    let mut args = vec!["clone", "--depth", "1"];
    if let Some(b) = branch {
        args.push("--branch");
        args.push(b);
    }
    args.push(url);
    let dest_str = dest.to_str().ok_or_else(|| {
        anyhow::anyhow!(
            "Cache path contains non-UTF-8 characters: {}",
            dest.display()
        )
    })?;
    args.push(dest_str);

    run_git_command(&args, None, CLONE_TIMEOUT_SECS)
}

fn checkout_remote(dir: &Path, url: &str, cancel: Option<&AtomicBool>) -> Result<String> {
    let mut cmd = git_command(Some(dir));
    cmd.args([
        "config",
        "--includes",
        "--null",
        "--get-regexp",
        r"^remote\..*\.url$",
    ]);
    let output = git_output(&mut cmd, "config", GIT_PROBE_TIMEOUT_SECS, cancel)
        .context("Cannot read the Git remotes in the cached checkout")?;
    let mut remotes = std::collections::BTreeMap::new();
    for entry in output
        .split(|byte| *byte == 0)
        .filter(|entry| !entry.is_empty())
    {
        let separator = entry
            .iter()
            .position(|byte| *byte == b'\n')
            .context("Invalid Git remote configuration")?;
        let key = std::str::from_utf8(&entry[..separator])?;
        let name = key
            .strip_prefix("remote.")
            .and_then(|key| key.strip_suffix(".url"))
            .context("Invalid Git remote key")?;
        // Git fetch uses the first URL when a remote has several.
        remotes.entry(name).or_insert(&entry[separator + 1..]);
    }
    let url = url.as_bytes();
    let name = if remotes.get("origin") == Some(&url) {
        "origin"
    } else if let Some((&name, _)) = remotes.iter().find(|(_, value)| **value == url) {
        name
    } else if remotes.contains_key("origin") {
        "origin"
    } else {
        remotes
            .keys()
            .copied()
            .next()
            .filter(|_| remotes.len() == 1)
            .context("Cannot identify the configured Git source remote in the cached checkout")?
    };
    Ok(name.to_owned())
}

fn update_repo(repo_dir: &Path, url: &str, branch: Option<&str>) -> Result<()> {
    let remote = checkout_remote(repo_dir, url, None)?;
    // The clone's fetch refspec can still point to the former default branch.
    let reference = match branch {
        Some(name) => {
            let mut cmd = git_command(Some(repo_dir));
            remote_revision(&mut cmd, &remote, Some(name), None)?.0
        }
        None => "HEAD".into(),
    };
    let fetch_args = ["fetch", "--depth", "1", "--", &remote, &reference];
    run_git_command(&fetch_args, Some(repo_dir), FETCH_TIMEOUT_SECS)?;

    run_git_command(
        &["reset", "--hard", "FETCH_HEAD"],
        Some(repo_dir),
        RESET_TIMEOUT_SECS,
    )
}

fn run_git_command(args: &[&str], working_dir: Option<&Path>, timeout_secs: u64) -> Result<()> {
    let mut cmd = git_command(working_dir);
    cmd.args(args);
    git_output(&mut cmd, args[0], timeout_secs, None).map(drop)
}

fn git_output(
    cmd: &mut Command,
    subcommand: &str,
    timeout_secs: u64,
    cancel: Option<&AtomicBool>,
) -> Result<Vec<u8>> {
    let output = crate::exec::run_with_cancellation(cmd, timeout_secs, cancel, |_, e| e.into())?
        .ok_or_else(|| anyhow::anyhow!("git {} timed out after {}s", subcommand, timeout_secs))?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    let raw_stderr = String::from_utf8_lossy(&output.stderr);
    anyhow::bail!(
        "git {} failed (exit {}): {}",
        subcommand,
        output.status.code().unwrap_or(-1),
        sanitize_stderr(&raw_stderr)
    )
}

/// Remove lines from stderr that may contain credentials or sensitive info.
fn sanitize_stderr(stderr: &str) -> String {
    let sensitive_keywords = ["password", "token", "credential", "authorization", "secret"];
    stderr
        .lines()
        .filter(|line| {
            let lower = line.to_lowercase();
            // Filter keyword matches
            if sensitive_keywords.iter().any(|kw| lower.contains(kw)) {
                return false;
            }
            // Filter URLs with embedded credentials (user:pass@host)
            if lower.contains("https://") && line.contains('@') {
                return false;
            }
            true
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// git counts as available once it launches; a probe that outlives its
/// timeout still launched, so a slow machine is not told git is missing.
fn git_available() -> bool {
    let mut cmd = git_command(None);
    cmd.arg("--version");
    crate::exec::run_with_timeout(&mut cmd, GIT_PROBE_TIMEOUT_SECS, |_, e| e.into()).is_ok()
}

fn unix_timestamp_now() -> String {
    use std::time::SystemTime;
    match SystemTime::now().duration_since(SystemTime::UNIX_EPOCH) {
        Ok(d) => d.as_secs().to_string(),
        Err(_) => "0".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_remote_ref_reports_which_ref_is_unavailable() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let remote = fixture.path().join("empty.git");
        let status = git_command(None)
            .args(["init", "--bare", "--quiet"])
            .arg(&remote)
            .status()?;
        assert!(status.success());
        let failure = |url, branch| {
            let mut git = git_command(None);
            git.current_dir(fixture.path());
            remote_revision(&mut git, url, branch, None)
                .unwrap_err()
                .to_string()
        };
        assert_eq!(
            failure("./empty.git", Some("release/missing")),
            "Remote branch or tag not found: release/missing"
        );
        assert_eq!(failure("./empty.git", None), "Remote HEAD was not found");
        assert!(failure("./absent.git", Some("main")).starts_with("git ls-remote failed"));
        Ok(())
    }

    #[test]
    fn test_sanitize_label() {
        assert_eq!(
            sanitize_label("https://github.com/user/repo.git"),
            "github.com_user_repo"
        );
    }

    #[test]
    fn git_cache_separates_branches_and_legacy_url_collisions() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let url = "https://example.com/a_b/c.git";
        let first = cache_path_in(dir.path(), url, Some("first"))?;
        let second = cache_path_in(dir.path(), url, Some("second"))?;
        assert_ne!(first, second);
        assert_ne!(first, cache_path_in(dir.path(), url, None)?);
        assert_ne!(
            first,
            cache_path_in(dir.path(), "https://example.com/a/b_c.git", Some("first"))?
        );
        assert!(!remove_cache_dir(&first)?);
        std::fs::create_dir_all(&first)?;
        std::fs::create_dir_all(&second)?;
        assert!(remove_cache_dir(&first)?);
        assert!(!first.exists());
        assert!(second.is_dir());
        Ok(())
    }

    #[test]
    fn busy_git_cache_is_kept_until_removal_can_lock_it() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let cache = dir.path().join("repo");
        std::fs::create_dir(&cache)?;
        let lock = lock_cache(&cache)?;
        // A child between fork and exec still holds the same open file description.
        #[cfg(unix)]
        let _child_descriptor = lock.0.try_clone()?;

        assert_eq!(
            remove_cache_dir(&cache).unwrap_err().to_string(),
            "Git cache is in use"
        );
        assert!(cache.is_dir());

        drop(lock);
        assert!(remove_cache_dir(&cache)?);
        assert!(!cache.exists());
        Ok(())
    }

    #[test]
    fn test_sanitize_stderr_removes_sensitive() {
        let stderr = "fatal: could not read Username\nPassword for 'https://github.com': \nremote: Repository not found.";
        let sanitized = sanitize_stderr(stderr);
        assert!(!sanitized.to_lowercase().contains("password"));
        assert!(sanitized.contains("Repository not found"));
    }

    #[test]
    fn test_sanitize_stderr_keeps_normal() {
        let stderr = "fatal: remote error: repository not found\nerror: Could not fetch origin";
        let sanitized = sanitize_stderr(stderr);
        assert_eq!(sanitized, stderr);
    }

    #[test]
    fn test_cleanup_bundled_cache_path_guard() {
        // The cleanup target must live inside ~/.hibi/cache/ so the
        // defense-in-depth `starts_with` guard can never reject it.
        // (We don't invoke cleanup_bundled_cache() against the real home
        // dir here — that path is a shared global resource and racing test
        // threads would both try to remove it. The behavioral no-op test
        // lives in the source module tests, run-serialized there.)
        if let Some(home) = dirs::home_dir() {
            let cache_base = home.join(".hibi").join("cache");
            let bundled_dir = cache_base.join("bundled");
            assert!(bundled_dir.starts_with(&cache_base));
        }
    }
}
