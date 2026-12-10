use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Result;

use super::invocation::GlobalConfig;
use super::publish::StagedSharedConfig;
use super::rewrite::{CheckoutIncludes, append_config_entry};
use super::{GIT_PROBE_TIMEOUT_SECS, git_command, git_output, read_git};

pub(super) fn stage_shared_config(
    command: &mut Command,
    source: &Path,
    directory: &Path,
    roots: &[(String, PathBuf)],
    includes: &mut CheckoutIncludes<'_>,
) -> Result<(Vec<StagedSharedConfig>, Option<GlobalConfig>)> {
    let mut staged = Vec::new();
    let mut stage = |name, target: PathBuf| -> Result<PathBuf> {
        let path = directory.join(name);
        let document = if target.try_exists()? {
            includes.rewrite(&target)?
        } else {
            Default::default()
        };
        staged.push(StagedSharedConfig::new(path.clone(), target, document)?);
        Ok(path)
    };
    if !ignore_system_config(source)?
        && let Some(system) = system_config(source, roots)
    {
        command.env("GIT_CONFIG_SYSTEM", stage("system", system)?);
    }

    let global = stage_global_config(source, directory, stage)?;
    if let Some(global) = &global {
        command.env("GIT_CONFIG_GLOBAL", &global.implicit);
    }
    Ok((staged, global))
}

fn ignore_system_config(source: &Path) -> Result<bool> {
    let Some(value) = std::env::var_os("GIT_CONFIG_NOSYSTEM") else {
        return Ok(false);
    };
    let mut setting = OsString::from("hibi.ignoreSystem=");
    setting.push(value);
    let mut git = git_command(None);
    git.current_dir(source).arg("-c").arg(setting);
    git.args(["config", "--bool", "--get", "hibi.ignoreSystem"]);
    let output = git_output(&mut git, "config", GIT_PROBE_TIMEOUT_SECS, None)?;
    Ok(std::str::from_utf8(&output)?.trim_end() == "true")
}

fn system_config(source: &Path, roots: &[(String, PathBuf)]) -> Option<PathBuf> {
    config_override(source, "GIT_CONFIG_SYSTEM")
        .or_else(|| {
            roots
                .iter()
                .find(|(scope, _)| scope == "system")
                .map(|(_, path)| path.clone())
        })
        .or_else(|| {
            read_git(source, &["var", "GIT_CONFIG_SYSTEM"], None)
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
        })
}

fn stage_global_config(
    source: &Path,
    directory: &Path,
    mut stage: impl FnMut(&'static str, PathBuf) -> Result<PathBuf>,
) -> Result<Option<GlobalConfig>> {
    if let Some(override_path) = std::env::var_os("GIT_CONFIG_GLOBAL") {
        if override_path.is_empty() {
            return Ok(None);
        }
        let home = stage("global-override", source.join(override_path))?;
        return Ok(Some(GlobalConfig {
            implicit: home.clone(),
            home,
            xdg: None,
        }));
    }
    let home = crate::paths::require_home_dir()?;
    let xdg = std::env::var_os("XDG_CONFIG_HOME")
        .filter(|value| !value.is_empty())
        .map_or_else(|| home.join(".config"), |path| source.join(path));
    let home_config = home.join(".gitconfig");
    let xdg_config = xdg.join("git/config");
    let home = stage("home-config", home_config)?;
    let xdg = stage("xdg-config", xdg_config)?;
    let implicit = combine_global(directory, &xdg, &home)?;
    Ok(Some(GlobalConfig {
        implicit,
        home,
        xdg: Some(xdg),
    }))
}

fn config_override(source: &Path, name: &str) -> Option<PathBuf> {
    std::env::var_os(name)
        .filter(|path| !path.is_empty())
        .map(|path| source.join(path))
}

fn combine_global(directory: &Path, xdg: &Path, home: &Path) -> Result<PathBuf> {
    let mut contents = Vec::new();
    for path in [xdg, home] {
        append_config_entry(
            &mut contents,
            b"include.path",
            Some(path.as_os_str().as_encoded_bytes()),
        )?;
    }
    let path = directory.join("combined-global");
    std::fs::write(&path, contents)?;
    Ok(path)
}
