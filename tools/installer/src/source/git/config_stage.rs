pub(crate) mod invocation;
mod publish;
mod rewrite;
mod shared;
pub(super) mod transaction;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use super::{
    CHECKOUT_TIMEOUT_SECS, CLONE_TIMEOUT_SECS, CacheLock, FETCH_TIMEOUT_SECS,
    GIT_PROBE_TIMEOUT_SECS, git_command, git_output, read_git,
};
pub(super) use publish::PreparedConfigWrite;
#[cfg(test)]
pub(super) use publish::prepare_config_write;
use publish::{StagedLocalConfig, StagedSharedConfig};
use rewrite::{CheckoutIncludes, config_parts, is_config_include};

pub(super) fn clone_checkout(
    args: &[&str],
    staged: &Path,
    lock: &CacheLock,
) -> Result<Vec<PreparedConfigWrite>> {
    let source = std::env::current_dir()?;
    let parent = staged.parent().context("Missing Git staging directory")?;
    let directory = tempfile::tempdir_in(parent)?;
    let mut clone = git_command(None);
    let roots = config_origins(&source, None, "--no-includes")?;
    let active = config_origins(&source, None, "--includes")?;
    let mut includes = CheckoutIncludes {
        source: &source,
        staged,
        directory: directory.path(),
        stage_key: Vec::new(),
        active: active
            .into_iter()
            .filter_map(|(_, path)| path.canonicalize().ok())
            .collect(),
        mirrors: Default::default(),
        mirror_writes: Vec::new(),
        matches: Default::default(),
    };
    let (mut shadows, global) =
        shared::stage_shared_config(&mut clone, &source, directory.path(), &roots, &mut includes)?;
    stage_command_config(&mut clone, &source, None, &mut includes)?;
    shadows.extend(includes.mirror_writes);
    invocation::route_config_commands(
        &mut clone,
        directory.path(),
        global,
        shadows.iter().map(StagedSharedConfig::route).collect(),
    )?;
    if let Some(template) = private_clone_template(&source, directory.path())? {
        clone.env("GIT_TEMPLATE_DIR", template);
    }
    clone.args(args);
    lock.run_git(clone, "clone", CLONE_TIMEOUT_SECS, None)?;
    shadows
        .into_iter()
        .filter_map(|config| config.finish().transpose())
        .collect()
}

fn private_clone_template(source: &Path, directory: &Path) -> Result<Option<PathBuf>> {
    let template = super::probe::clone_template(directory, None)?;
    if template.as_os_str().is_empty() {
        return Ok(None);
    }
    let template = source.join(template);
    let config = template.join("config");
    match std::fs::symlink_metadata(&config) {
        Ok(metadata) if metadata.is_symlink() => {}
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error).context("Cannot inspect the Git template config"),
    }
    // Clone adds remote and branch settings to its local config before running checkout hooks.
    let private = directory.join("template");
    super::copy_checkout(&template.canonicalize()?, &private)?;
    let destination = private.join("config");
    std::fs::remove_file(&destination)?;
    if config.try_exists()? {
        std::fs::write(destination, std::fs::read(config)?)?;
    }
    Ok(Some(private))
}

pub(super) fn reset_checkout(
    source: &Path,
    staged: &Path,
    remote: &str,
    reference: &str,
    lock: &CacheLock,
) -> Result<Vec<PreparedConfigWrite>> {
    let parent = staged.parent().context("Missing Git staging directory")?;
    let directory = tempfile::tempdir_in(parent)?;
    let mut reset = git_command(Some(staged));
    let (local, shared) = stage_checkout_config(&mut reset, source, staged, directory.path())?;
    let mut fetch = configured_checkout(staged, &reset);
    verify_checkout_config(source, staged, &reset)?;
    fetch.args(["fetch", "--depth", "1", "--", remote, reference]);
    lock.run_git(fetch, "fetch", FETCH_TIMEOUT_SECS, None)?;
    reset.args(["reset", "--hard", "FETCH_HEAD^{commit}"]);
    lock.run_git(reset, "reset", CHECKOUT_TIMEOUT_SECS, None)?;

    let staged = staged.canonicalize()?;
    let mut writes = Vec::new();
    for config in local {
        if let Some(write) = config.restore()? {
            if write.target.starts_with(&staged) {
                write.publish()?;
            } else {
                writes.push(write);
            }
        }
    }
    for config in shared {
        if let Some(write) = config.finish()? {
            if write.target.starts_with(&staged) {
                write.publish()?;
            } else {
                writes.push(write);
            }
        }
    }
    Ok(writes)
}

fn configured_checkout(staged: &Path, reset: &Command) -> Command {
    let mut candidate = git_command(Some(staged));
    for (name, value) in reset.get_envs() {
        match value {
            Some(value) => {
                candidate.env(name, value);
            }
            None => {
                candidate.env_remove(name);
            }
        }
    }
    candidate
}

fn verify_checkout_config(source: &Path, staged: &Path, reset: &Command) -> Result<()> {
    let read = |mut git: Command, scope: &[&str]| -> Result<_> {
        git.args(["config", "--null", "--show-scope", "--list"])
            .args(scope);
        let output = crate::exec::run_with_cancellation(
            &mut git,
            GIT_PROBE_TIMEOUT_SECS,
            None,
            |_, error| error.into(),
        )?
        .context("Git configuration check timed out")?;
        if !output.status.success() {
            return Ok((output.status.code(), Vec::new()));
        }
        let output = output.stdout;
        let fields: Vec<_> = output.split(|&byte| byte == 0).collect();
        Ok((
            Some(0),
            fields
                .chunks_exact(2)
                .filter(|field| !is_config_include(config_parts(field[1]).0))
                .map(|field| (field[0].to_vec(), field[1].to_vec()))
                .collect(),
        ))
    };
    for scope in [
        ["--includes"].as_slice(),
        &["--global", "--no-includes"],
        &["--global", "--includes"],
        &["--system", "--no-includes"],
        &["--local", "--no-includes"],
    ] {
        let (status, original) = read(git_command(Some(source)), scope)?;
        anyhow::ensure!(
            (scope != ["--includes"] || status == Some(0))
                && (status, original) == read(configured_checkout(staged, reset), scope)?,
            "The staged Git checkout does not preserve the original Git configuration for {}",
            scope.join(" "),
        );
    }
    Ok(())
}

fn stage_checkout_config(
    reset: &mut Command,
    source: &Path,
    staged: &Path,
    directory: &Path,
) -> Result<([StagedLocalConfig; 2], Vec<StagedSharedConfig>)> {
    let git_dir = read_git(staged, &["rev-parse", "--absolute-git-dir"], None)
        .context("Cannot identify staged Git directory")?;
    let mut stage_key = b"includeif.gitdir:".to_vec();
    for byte in git_dir.bytes() {
        if matches!(byte, b'*' | b'?' | b'[' | b']' | b'\\') {
            stage_key.push(b'\\');
        }
        stage_key.push(byte);
    }
    stage_key.extend_from_slice(b".path");
    let roots = config_origins(source, Some(source), "--no-includes")?;
    let active = config_origins(source, Some(source), "--includes")?;
    let mut includes = CheckoutIncludes {
        source,
        staged,
        directory,
        stage_key,
        active: active
            .into_iter()
            .filter_map(|(_, path)| path.canonicalize().ok())
            .collect(),
        mirrors: Default::default(),
        mirror_writes: Vec::new(),
        matches: Default::default(),
    };
    std::fs::write(
        directory.join("include-marker"),
        b"[hibi-checkout]\nmatched = yes\n",
    )?;

    let (mut shared, global) =
        shared::stage_shared_config(reset, source, directory, &roots, &mut includes)?;
    stage_command_config(reset, source, Some(source), &mut includes)?;

    let mut local = |name| {
        let file = source.join(".git").join(name);
        let contents = if file.try_exists()? {
            includes.rewrite(&file)?
        } else {
            Default::default()
        };
        StagedLocalConfig::new(staged, directory, name, contents)
    };
    let local = [local("config")?, local("config.worktree")?];
    invocation::route_config_commands(
        reset,
        directory,
        global,
        shared
            .iter()
            .chain(&includes.mirror_writes)
            .map(StagedSharedConfig::route)
            .collect(),
    )?;
    let original = source.canonicalize()?;
    let staged = staged.canonicalize()?;
    for mut config in includes.mirror_writes {
        config.redirect_checkout(&original, &staged)?;
        shared.push(config);
    }
    Ok((local, shared))
}

fn stage_command_config(
    git: &mut Command,
    source: &Path,
    checkout: Option<&Path>,
    includes: &mut CheckoutIncludes<'_>,
) -> Result<()> {
    let mut read = git_command(checkout);
    read.current_dir(source);
    read.args([
        "config",
        "--null",
        "--no-includes",
        "--show-scope",
        "--list",
    ]);
    let output = git_output(&mut read, "config", GIT_PROBE_TIMEOUT_SECS, None)?;
    let fields: Vec<_> = output.split(|&byte| byte == 0).collect();
    let command = fields
        .chunks_exact(2)
        .filter(|entry| entry[0] == b"command")
        .map(|entry| entry[1]);
    if command
        .clone()
        .any(|record| is_config_include(config_parts(record).0))
    {
        let shadow = includes.directory.join("command");
        let contents = includes.rewrite_entries(None, command)?;
        std::fs::write(&shadow, contents.bytes)?;
        git.env_remove("GIT_CONFIG_PARAMETERS")
            .env("GIT_CONFIG_COUNT", "1")
            .env("GIT_CONFIG_KEY_0", "include.path")
            .env("GIT_CONFIG_VALUE_0", shadow);
    }

    Ok(())
}

fn config_origins(
    source: &Path,
    checkout: Option<&Path>,
    includes: &str,
) -> Result<Vec<(String, PathBuf)>> {
    let mut read = git_command(checkout);
    read.current_dir(source);
    read.args([
        "config",
        "--null",
        includes,
        "--show-origin",
        "--show-scope",
        "--list",
    ]);
    let output = git_output(&mut read, "config", GIT_PROBE_TIMEOUT_SECS, None)?;
    let fields: Vec<_> = output.split(|&byte| byte == 0).collect();
    fields
        .chunks_exact(3)
        .filter_map(|entry| {
            let file = entry[1].strip_prefix(b"file:")?;
            Some((|| {
                Ok((
                    std::str::from_utf8(entry[0])?.to_owned(),
                    source.join(std::str::from_utf8(file)?),
                ))
            })())
        })
        .collect()
}
