use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::AtomicBool;

use anyhow::{Context, Result};

use super::{
    CacheLock, FETCH_TIMEOUT_SECS, GIT_PROBE_TIMEOUT_SECS, cache_path_for, git_command, git_output,
    legacy_checkout, pending, published_checkout, read_git, transaction, try_lock_cache,
    validate_branch, validate_git_url,
};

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
    let (revision, checkout) = if let Some(cache) = published_checkout(&cache) {
        let remote = checkout_remote(&cache, url, Some(cancel))?;
        let revision = check_remote(git_command(Some(&cache)), &remote, branch, cancel, None)?;
        (revision, Some(cache))
    } else {
        let Some(revision) = check_first_clone(&cache, url, branch, cancel)? else {
            return Ok(false);
        };
        (revision, legacy_checkout(url, branch, Some(cancel)))
    };
    let Some(cache) = checkout else {
        return Ok(true);
    };
    let head = read_git(&cache, &["rev-parse", "--verify", "HEAD"], Some(cancel))
        .context("Cannot read the cached Git revision")?;
    Ok(head != revision)
}

fn check_first_clone(
    cache: &Path,
    url: &str,
    branch: Option<&str>,
    cancel: &AtomicBool,
) -> Result<Option<String>> {
    let parent = cache
        .parent()
        .context("Git cache has no parent directory")?;
    std::fs::create_dir_all(parent)?;
    let Some(lock) = try_lock_cache(cache)? else {
        return Ok(None);
    };
    if pending::is_pending(cache) || transaction::record_path(cache).try_exists()? {
        return Ok(None);
    }
    match std::fs::symlink_metadata(cache) {
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(error).context("Cannot inspect the Git cache"),
    }
    let staging = tempfile::tempdir_in(parent)?;
    // The repository location must match a real clone for conditional Git settings.
    pending::begin(cache)?;
    let checked = clone_probe(&cache.join(".git"), staging.path(), url, cancel, &lock)
        .and_then(|(cmd, remote)| check_remote(cmd, &remote, branch, cancel, Some(&lock)));
    if let Err(recovery) = pending::recover(cache) {
        if let Err(error) = checked {
            anyhow::bail!("{error:#}. Cannot clean up the Git update check: {recovery:#}");
        }
        return Err(recovery).context("Cannot clean up the Git update check");
    }
    checked.map(Some)
}

fn check_remote(
    mut cmd: Command,
    remote: &str,
    branch: Option<&str>,
    cancel: &AtomicBool,
    lock: Option<&CacheLock>,
) -> Result<String> {
    // A startup check must not open a credential prompt over the workspace picker.
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .env_remove("GIT_ASKPASS")
        .env_remove("SSH_ASKPASS")
        .env("SSH_ASKPASS_REQUIRE", "never")
        .args(["-c", "credential.interactive=false", "-c", "core.askPass="]);
    Ok(remote_revision(cmd, remote, branch, Some(cancel), lock)?.1)
}

fn clone_probe(
    git_dir: &Path,
    staging: &Path,
    url: &str,
    cancel: &AtomicBool,
    lock: &CacheLock,
) -> Result<(Command, String)> {
    let git = || {
        let mut cmd = git_command(None);
        cmd.arg("--git-dir")
            .arg(git_dir)
            .args(["-c", "core.hooksPath=/dev/null"]);
        cmd
    };
    let run = |mut command: Command, args: &[&str]| {
        command.args(args);
        lock.run_git(command, args[0], GIT_PROBE_TIMEOUT_SECS, Some(cancel))
    };
    let init = |template: &Path| {
        let mut cmd = git();
        cmd.args(["init", "--bare", "--quiet", "--template"])
            .arg(template)
            .arg(git_dir);
        lock.run_git(cmd, "init", GIT_PROBE_TIMEOUT_SECS, Some(cancel))
    };
    init(Path::new(""))?;
    // Clone contacts the remote before it selects a local branch. Keep onbranch includes inactive.
    run(git(), &["symbolic-ref", "HEAD", "refs/hibi/clone-probe"])?;
    let template = clone_template(staging, Some(cancel))?;
    if !template.as_os_str().is_empty() && template.join("config").try_exists()? {
        // Git may copy config as a symlink and then write through it. Seed a regular config in
        // the private repository before Git copies the remaining template files, including includes.
        std::fs::copy(template.join("config"), git_dir.join("config"))?;
        init(&template)?;
    }
    let name = run(
        git(),
        &[
            "config",
            "--get",
            "--default",
            "origin",
            "clone.defaultRemoteName",
        ],
    )?;
    let name = std::str::from_utf8(&name)?.trim_end_matches(['\r', '\n']);
    run(
        git(),
        &["config", "--local", &format!("remote.{name}.url"), url],
    )?;
    Ok((git(), name.to_owned()))
}

pub(super) fn clone_template(staging: &Path, cancel: Option<&AtomicBool>) -> Result<PathBuf> {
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
    let output = git_output(&mut cmd, "config", GIT_PROBE_TIMEOUT_SECS, cancel)?;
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
pub(super) fn remote_revision(
    mut cmd: Command,
    remote: &str,
    branch: Option<&str>,
    cancel: Option<&AtomicBool>,
    lock: Option<&CacheLock>,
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
    let output = match lock {
        Some(lock) => lock.run_git(cmd, "ls-remote", FETCH_TIMEOUT_SECS, cancel),
        None => git_output(&mut cmd, "ls-remote", FETCH_TIMEOUT_SECS, cancel),
    }?;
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

pub(super) fn checkout_remote(
    dir: &Path,
    url: &str,
    cancel: Option<&AtomicBool>,
) -> Result<String> {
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
