pub(crate) mod invocation;
mod publish;
mod rewrite;
mod shared;
pub(super) mod transaction;

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use super::{
    CLONE_TIMEOUT_SECS, CacheLock, GIT_PROBE_TIMEOUT_SECS, git_command, git_output, read_git,
};
pub(super) use publish::PreparedConfigWrite;
use publish::StagedSharedConfig;
#[cfg(test)]
pub(super) use publish::prepare_config_write;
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
    let roots = config_origins(&source, "--no-includes")?;
    let active = config_origins(&source, "--includes")?;
    let mut includes = CheckoutIncludes {
        directory: directory.path(),
        active: active
            .into_iter()
            .filter_map(|(_, path)| path.canonicalize().ok())
            .collect(),
        mirrors: Default::default(),
        mirror_writes: Vec::new(),
    };
    let (mut shadows, global) =
        shared::stage_shared_config(&mut clone, &source, directory.path(), &roots, &mut includes)?;
    stage_command_config(&mut clone, &source, &mut includes)?;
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
    super::copy_template(&template.canonicalize()?, &private)?;
    let destination = private.join("config");
    std::fs::remove_file(&destination)?;
    if config.try_exists()? {
        std::fs::write(destination, std::fs::read(config)?)?;
    }
    Ok(Some(private))
}

fn stage_command_config(
    git: &mut Command,
    source: &Path,
    includes: &mut CheckoutIncludes<'_>,
) -> Result<()> {
    let mut read = git_command(None);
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

fn config_origins(source: &Path, includes: &str) -> Result<Vec<(String, PathBuf)>> {
    let mut read = git_command(None);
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
