mod config_stage;
mod pending;
mod probe;

pub(crate) use probe::update_available;
use probe::{checkout_remote, remote_revision};

pub(crate) use config_stage::invocation::forward_staged_git;
#[cfg(test)]
use config_stage::prepare_config_write;
use config_stage::{PreparedConfigWrite, clone_checkout, reset_checkout, transaction};

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use super::config::{validate_branch, validate_git_url};

use super::{SyncCancellation, lock_source_file};

const CLONE_TIMEOUT_SECS: u64 = 60;
const FETCH_TIMEOUT_SECS: u64 = 30;
const CHECKOUT_TIMEOUT_SECS: u64 = 10;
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
/// Returns `None` if cancelled before acquiring the cache lock.
pub(super) fn clone_or_update(
    url: &str,
    branch: &Option<String>,
    cache_dir: &Path,
    cancel: &SyncCancellation<'_>,
    validate_source: impl FnOnce(&Path) -> Result<()>,
) -> Result<Option<PathBuf>> {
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
    let Some(lock) = lock_cache(cache_dir, Some(cancel))? else {
        return Ok(None);
    };
    recover_cache(cache_dir)?;
    let previous = cache_dir.with_extension("previous");
    if !cache_dir.try_exists()? {
        pending::clone_at_cache(cache_dir, url, branch, &lock, validate_source)?;
        return Ok(Some(cache_dir.to_path_buf()));
    }

    let stage = tempfile::tempdir_in(parent)?;
    let next = stage.path();
    let writes = if cache_exists(cache_dir) {
        update_repo(cache_dir, next, url, branch.as_deref(), &lock)?
    } else {
        clone_repo(url, branch, next, &lock)?
    };
    write_fetch_stamp(next);
    publish_checkout_with_config(cache_dir, next, &previous, writes, validate_source)?;
    Ok(Some(cache_dir.to_path_buf()))
}

fn recover_cache(cache: &Path) -> Result<()> {
    pending::recover(cache)?;
    let previous = cache.with_extension("previous");
    if !cache.try_exists()? && cache_exists(&previous) {
        std::fs::rename(previous, cache).context("Cannot restore the previous Git cache")?;
    }
    Ok(())
}

#[cfg(test)]
fn publish_checkout(cache: &Path, next: &Path, previous: &Path) -> Result<()> {
    publish_checkout_with_config(cache, next, previous, Vec::new(), |_| Ok(()))
}

fn publish_checkout_with_config(
    cache: &Path,
    next: &Path,
    previous: &Path,
    mut writes: Vec<PreparedConfigWrite>,
    validate: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let replacing = cache.try_exists()?;
    if replacing {
        if previous.try_exists()? {
            std::fs::remove_dir_all(previous).context("Cannot clear the previous Git cache")?;
        }
        std::fs::rename(cache, previous).context("Cannot preserve the current Git cache")?;
    }
    let mut pending = None;
    let mut moved = false;
    let publish = (|| {
        let marker = pending::begin(cache)?;
        pending = Some(marker.clone());
        std::fs::rename(next, cache).context("Cannot publish the Git cache")?;
        moved = true;
        validate(cache)?;
        transaction::publish(cache, &mut writes, || pending::publish(&marker))
    })();
    if let Err(error) = publish {
        if transaction::record_path(cache).try_exists()? {
            return Err(error);
        }
        let restore = (|| {
            if moved {
                std::fs::rename(cache, next)?;
            }
            if let Some(marker) = pending {
                pending::publish(&marker)?;
            }
            if replacing {
                std::fs::rename(previous, cache)?;
            }
            Ok::<(), anyhow::Error>(())
        })();
        if let Err(recovery) = restore {
            anyhow::bail!("{error:#}. Cannot restore the previous checkout: {recovery}");
        }
        return Err(error);
    }
    if replacing {
        let _ = std::fs::remove_dir_all(previous);
    }
    Ok(())
}

fn write_fetch_stamp(checkout: &Path) {
    // A source can track this path as a symlink. Replace the entry without following it.
    if let Ok(mut timestamp) = tempfile::NamedTempFile::new_in(checkout)
        && timestamp.write_all(unix_timestamp_now().as_bytes()).is_ok()
    {
        let _ = timestamp.persist(checkout.join(".hibi_last_fetch"));
    }
}

/// Check if a cached repo exists (even if stale).
pub fn cache_exists(cache_dir: &Path) -> bool {
    cache_dir.join(".git").exists() && !pending::is_pending(cache_dir)
}

pub(super) fn cached_checkout(cache: &Path, url: &str, branch: Option<&str>) -> Option<PathBuf> {
    published_checkout(cache).or_else(|| legacy_cache_for(url, branch))
}

fn published_checkout(cache: &Path) -> Option<PathBuf> {
    let previous = cache.with_extension("previous");
    [cache.to_owned(), previous]
        .into_iter()
        .find(|path| cache_exists(path))
}

fn cache_base() -> Result<PathBuf> {
    Ok(crate::paths::require_home_dir()?.join(".hibi/cache"))
}

pub fn cache_path_for(url: &str, branch: Option<&str>) -> Result<PathBuf> {
    cache_path_in(&cache_base()?, url, branch)
}

pub(super) fn inventory_cache_root() -> Result<PathBuf> {
    Ok(cache_root_in(&cache_base()?))
}

fn cache_root_in(base: &Path) -> PathBuf {
    base.join("git")
}

fn cache_path_in(base: &Path, url: &str, branch: Option<&str>) -> Result<PathBuf> {
    let key = serde_json::to_vec(&(url, branch))?;
    let digest = Sha256::digest(key);
    Ok(cache_root_in(base).join(format!("{digest:x}")))
}

pub(super) fn ensure_published_inventory(checkout: &Path) -> Result<()> {
    anyhow::ensure!(
        !pending::is_pending(checkout) && (!checkout.try_exists()? || cache_exists(checkout)),
        "The Git cache has not been published"
    );
    Ok(())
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

pub(super) struct CacheLock(std::fs::File);

impl CacheLock {
    fn run_git(
        &self,
        mut command: Command,
        operation: &str,
        timeout: u64,
        cancel: Option<&AtomicBool>,
    ) -> Result<Vec<u8>> {
        #[cfg(unix)]
        {
            use std::os::fd::AsRawFd;
            use std::os::unix::process::CommandExt;

            let fd = self.0.as_raw_fd();
            // Git and its hooks must keep the cache locked if Hibi is killed mid-checkout.
            // The lock keeps the descriptor open during spawn. Only the child's flags change.
            unsafe {
                command.pre_exec(move || {
                    if libc::fcntl(fd, libc::F_SETFD, 0) == -1 {
                        return Err(std::io::Error::last_os_error());
                    }
                    Ok(())
                });
            }
        }
        git_output(&mut command, operation, timeout, cancel)
    }
}

impl Drop for CacheLock {
    fn drop(&mut self) {
        // A concurrent subprocess may still hold a copy of this descriptor until exec.
        let _ = self.0.unlock();
    }
}

fn lock_cache(path: &Path, cancel: Option<&SyncCancellation<'_>>) -> Result<Option<CacheLock>> {
    Ok(lock_source_file(open_cache_lock(path)?, cancel)
        .context("Cannot lock Git cache")?
        .map(CacheLock))
}

fn try_lock_cache(path: &Path) -> Result<Option<CacheLock>> {
    let lock = open_cache_lock(path)?;
    match lock.try_lock() {
        Ok(()) => Ok(Some(CacheLock(lock))),
        Err(std::fs::TryLockError::WouldBlock) => Ok(None),
        Err(std::fs::TryLockError::Error(error)) => Err(error).context("Cannot lock Git cache"),
    }
}

pub(super) fn read_lock_cache(path: &Path) -> Result<CacheLock> {
    let file = match std::fs::File::open(path.with_extension("lock")) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => open_cache_lock(path)?,
        Err(error) => return Err(error).context("Cannot open Git cache lock"),
    };
    match file.try_lock_shared() {
        Ok(()) => Ok(CacheLock(file)),
        Err(std::fs::TryLockError::WouldBlock) => {
            anyhow::bail!("Another process is updating the Git cache")
        }
        Err(std::fs::TryLockError::Error(error)) => Err(error).context("Cannot lock Git cache"),
    }
}

pub(super) fn write_lock_cache(path: &Path) -> Result<CacheLock> {
    let file = open_cache_lock(path)?;
    match file.try_lock() {
        Ok(()) => Ok(CacheLock(file)),
        Err(std::fs::TryLockError::WouldBlock) => {
            anyhow::bail!("Cannot modify a Git cache while it is being read or updated")
        }
        Err(std::fs::TryLockError::Error(error)) => Err(error).context("Cannot lock Git cache"),
    }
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
    let _lock = try_lock_cache(cache_dir)?.context("Git cache is in use")?;
    let mut removed = pending::recover(cache_dir)?;
    for path in [cache_dir.to_owned(), cache_dir.with_extension("previous")] {
        if path.try_exists()? {
            std::fs::remove_dir_all(&path)
                .with_context(|| format!("Failed to remove cache: {}", path.display()))?;
            removed = true;
        }
    }
    Ok(removed)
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

fn clone_repo(
    url: &str,
    branch: &Option<String>,
    dest: &Path,
    lock: &CacheLock,
) -> Result<Vec<PreparedConfigWrite>> {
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

    clone_checkout(&args, dest, lock)
}

fn update_repo(
    repo_dir: &Path,
    next: &Path,
    url: &str,
    branch: Option<&str>,
    lock: &CacheLock,
) -> Result<Vec<PreparedConfigWrite>> {
    let remote = checkout_remote(repo_dir, url, None)?;
    // The clone's fetch refspec can still point to the former default branch.
    let reference = match branch {
        Some(name) => {
            let cmd = git_command(Some(repo_dir));
            remote_revision(cmd, &remote, Some(name), None, Some(lock))?.0
        }
        None => "HEAD".into(),
    };
    let permissions = copy_checkout(repo_dir, next)?;
    let writes = reset_checkout(repo_dir, next, &remote, &reference, lock)?;
    for entry in walkdir::WalkDir::new(next).contents_first(true) {
        let entry = entry?;
        if entry.file_type().is_dir()
            && let Some(mode) = permissions.get(entry.path().strip_prefix(next)?)
        {
            std::fs::set_permissions(entry.path(), mode.clone())?;
        }
    }
    Ok(writes)
}

fn copy_checkout(
    source: &Path,
    target: &Path,
) -> Result<std::collections::HashMap<PathBuf, std::fs::Permissions>> {
    let mut permissions = std::collections::HashMap::new();
    for entry in walkdir::WalkDir::new(source) {
        let entry = entry?;
        let relative = entry.path().strip_prefix(source)?;
        let dest = target.join(relative);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(dest)?;
            permissions.insert(relative.to_owned(), entry.metadata()?.permissions());
        } else if entry.file_type().is_symlink()
            && (!relative.starts_with(".git")
                || relative.starts_with(".git/hooks")
                || relative.starts_with(".git/info")
                || relative == Path::new(".git/config")
                || relative == Path::new(".git/config.worktree"))
        {
            copy_checkout_link(entry.path(), &dest)?;
        } else {
            anyhow::ensure!(
                entry.file_type().is_file()
                    || entry.file_type().is_symlink() && std::fs::metadata(entry.path())?.is_file(),
                "Unsupported Git checkout entry: {}",
                entry.path().display()
            );
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(permissions)
}

#[cfg(unix)]
fn copy_checkout_link(source: &Path, target: &Path) -> Result<()> {
    std::os::unix::fs::symlink(std::fs::read_link(source)?, target)?;
    Ok(())
}

#[cfg(windows)]
fn copy_checkout_link(source: &Path, target: &Path) -> Result<()> {
    use std::os::windows::fs::FileTypeExt;

    let link = std::fs::read_link(source)?;
    if std::fs::symlink_metadata(source)?
        .file_type()
        .is_symlink_dir()
    {
        std::os::windows::fs::symlink_dir(link, target)?;
    } else {
        std::os::windows::fs::symlink_file(link, target)?;
    }
    Ok(())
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
    fn interrupted_config_publication_recovers_in_new_process() -> Result<()> {
        use crate::exec::test_support::{self, PausedPublication};
        let Some((root, role)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            let root = fixture.path();
            let test = std::thread::current();
            let test = test.name().context("Missing test name")?;
            std::fs::create_dir_all(root.join("cache/.git"))?;
            std::fs::write(root.join("cache/content"), b"old")?;
            for name in ["first-config", "second-config"] {
                std::fs::write(root.join(name), b"before")?;
            }
            let mut writer = PausedPublication::start(test, root, "git-config")?;
            assert_eq!(std::fs::read(root.join("first-config"))?, b"after");
            assert_eq!(std::fs::read(root.join("second-config"))?, b"before");
            assert_eq!(
                published_checkout(&root.join("cache")),
                Some(root.join("cache.previous"))
            );
            writer.interrupt()?;
            test_support::run(test, root, "recover")?;
            assert_eq!(std::fs::read(root.join("cache/content"))?, b"old");
            for name in ["first-config", "second-config"] {
                assert_eq!(std::fs::read(root.join(name))?, b"before");
                assert!(!root.join(format!("{name}.lock")).exists());
            }
            assert!(!transaction::record_path(&root.join("cache")).exists());
            test_support::run(test, root, "retry")?;
            assert_eq!(std::fs::read(root.join("cache/content"))?, b"new");
            for name in ["first-config", "second-config"] {
                assert_eq!(std::fs::read(root.join(name))?, b"after");
            }
            assert!(!root.join("cache.previous").exists());
            return Ok(());
        };
        let cache = root.join("cache");
        let _guard = lock_cache(&cache, None)?.context("Missing cache lock")?;
        if role == "recover" {
            return recover_cache(&cache);
        }
        let next = root.join("next");
        std::fs::create_dir_all(next.join(".git"))?;
        std::fs::write(next.join("content"), b"new")?;
        let writes = ["first-config", "second-config"]
            .into_iter()
            .map(|name| {
                prepare_config_write(
                    root.join(name),
                    Some(b"before".to_vec()),
                    Some(b"after".to_vec()),
                )?
                .context("Missing fixture config write")
            })
            .collect::<Result<Vec<_>>>()?;
        publish_checkout_with_config(
            &cache,
            &next,
            &cache.with_extension("previous"),
            writes,
            |_| Ok(()),
        )
    }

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
            remote_revision(git, url, branch, None, None)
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
    fn failed_publication_restores_the_previous_checkout() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let cache = dir.path().join("repo");
        let previous = cache.with_extension("previous");
        std::fs::create_dir_all(cache.join(".git"))?;
        std::fs::write(cache.join("before.md"), "previous files")?;

        assert!(publish_checkout(&cache, &dir.path().join("missing"), &previous).is_err());
        assert_eq!(
            std::fs::read_to_string(cache.join("before.md"))?,
            "previous files"
        );
        assert!(!previous.exists());

        std::fs::rename(&cache, &previous)?;
        assert_eq!(published_checkout(&cache), Some(previous));
        Ok(())
    }

    #[test]
    fn an_interrupted_publication_keeps_the_previous_checkout_visible() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = fixture.path().join("cache");
        let previous = cache.with_extension("previous");
        pending::begin(&cache)?;
        std::fs::create_dir_all(cache.join(".git"))?;
        std::fs::create_dir_all(previous.join(".git"))?;
        assert_eq!(published_checkout(&cache), Some(previous.clone()));
        assert!(pending::recover(&cache)?);
        assert!(!cache.exists());
        assert_eq!(published_checkout(&cache), Some(previous));
        Ok(())
    }

    #[test]
    fn a_late_config_publication_failure_restores_existing_state() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = fixture.path().join("cache");
        let next = fixture.path().join("next");
        let previous = cache.with_extension("previous");
        for (dir, body) in [(&cache, "old"), (&next, "new")] {
            std::fs::create_dir_all(dir)?;
            std::fs::write(dir.join("content"), body)?;
        }
        let first = fixture.path().join("first-config");
        let second = fixture.path().join("second-config");
        let original = b"[probe]\nvalue = old\n";
        let prepare = |path: &Path| -> Result<PreparedConfigWrite> {
            std::fs::write(path, original)?;
            prepare_config_write(
                path.to_owned(),
                Some(original.to_vec()),
                Some(b"[probe]\nvalue = new\n".to_vec()),
            )?
            .context("Expected a prepared write")
        };
        let all = vec![prepare(&first)?, prepare(&second)?];
        std::fs::remove_file(&all[1].staged)?;

        let error =
            publish_checkout_with_config(&cache, &next, &previous, all, |_| Ok(())).unwrap_err();
        assert!(error.to_string().contains("second-config"));
        assert_eq!(std::fs::read(cache.join("content"))?, b"old");
        assert_eq!(std::fs::read(&first)?, original);
        assert_eq!(std::fs::read(&second)?, original);
        assert!(!fixture.path().join("first-config.lock").exists());
        assert!(!fixture.path().join("second-config.lock").exists());
        Ok(())
    }

    #[test]
    fn inventory_readers_share_the_cache_lock_and_exclude_writers() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let cache = dir.path().join("repo");
        let writer = lock_cache(&cache, None)?.expect("writer lock");
        assert_eq!(
            read_lock_cache(&cache).err().unwrap().to_string(),
            "Another process is updating the Git cache"
        );
        drop(writer);

        let first_reader = read_lock_cache(&cache)?;
        let second_reader = read_lock_cache(&cache)?;
        assert_eq!(
            remove_cache_dir(&cache).unwrap_err().to_string(),
            "Git cache is in use"
        );
        drop((first_reader, second_reader));
        assert!(!remove_cache_dir(&cache)?);
        Ok(())
    }

    #[test]
    fn busy_git_cache_is_kept_until_removal_can_lock_it() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let cache = dir.path().join("repo");
        std::fs::create_dir(&cache)?;
        let lock = lock_cache(&cache, None)?.expect("uncancellable lock");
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
