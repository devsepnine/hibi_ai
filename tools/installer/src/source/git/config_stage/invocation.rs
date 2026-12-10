use std::ffi::OsString;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

const ROUTE_ENV: &str = "HIBI_STAGED_GIT_CONFIG";
const GIT_NAME: &str = if cfg!(windows) { "git.exe" } else { "git" };

#[derive(Serialize, Deserialize)]
struct StagedInvocation {
    native: PathBuf,
    exec_path: PathBuf,
    global: Option<GlobalConfig>,
    files: Vec<(PathBuf, PathBuf)>,
}

#[derive(Serialize, Deserialize)]
pub(super) struct GlobalConfig {
    pub(super) implicit: PathBuf,
    pub(super) home: PathBuf,
    pub(super) xdg: Option<PathBuf>,
}

impl GlobalConfig {
    fn explicit(&self) -> &Path {
        self.xdg
            .as_deref()
            .filter(|xdg| !self.home.exists() && xdg.exists())
            .unwrap_or(&self.home)
    }
}

pub(super) fn route_config_commands(
    command: &mut Command,
    directory: &Path,
    global: Option<GlobalConfig>,
    files: Vec<(PathBuf, PathBuf)>,
) -> Result<()> {
    let path = std::env::var_os("PATH").context("Cannot locate Git without PATH")?;
    let cwd = std::env::current_dir()?;
    let native = std::env::split_paths(&path)
        .map(|entry| cwd.join(entry).join(GIT_NAME))
        .find(|candidate| is_executable(candidate))
        .context("Cannot locate the native Git executable")?;
    let output = super::git_output(
        Command::new(&native).arg("--exec-path"),
        "--exec-path",
        super::GIT_PROBE_TIMEOUT_SECS,
        None,
    )?;
    let exec_path = std::str::from_utf8(&output)?.trim_end_matches(['\r', '\n']);
    anyhow::ensure!(
        !exec_path.is_empty(),
        "Cannot identify the Git execution directory"
    );
    let exec_path = cwd.join(exec_path);
    let shim = directory.join(GIT_NAME);
    let executable = std::env::current_exe()?;
    #[cfg(unix)]
    std::os::unix::fs::symlink(executable, &shim)?;
    #[cfg(windows)]
    if std::fs::hard_link(&executable, &shim).is_err() {
        std::fs::copy(executable, &shim)?;
    }
    let route = directory.join("git-config-route.json");
    std::fs::write(
        &route,
        serde_json::to_vec(&StagedInvocation {
            native,
            exec_path: exec_path.clone(),
            global,
            files,
        })?,
    )?;
    command
        .env(ROUTE_ENV, route)
        // Git prepends its exec directory to the PATH it passes to a hook.
        .env("GIT_EXEC_PATH", directory)
        .env(
            "PATH",
            std::env::join_paths(
                [directory.to_owned(), exec_path]
                    .into_iter()
                    .chain(std::env::split_paths(&path)),
            )?,
        );
    Ok(())
}

fn is_executable(path: &Path) -> bool {
    std::fs::metadata(path).is_ok_and(|metadata| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            metadata.is_file() && metadata.permissions().mode() & 0o111 != 0
        }
        #[cfg(not(unix))]
        metadata.is_file()
    })
}

pub(crate) fn forward_staged_git() -> Result<()> {
    let mut args = std::env::args_os();
    let Some(program) = args.next() else {
        return Ok(());
    };
    let Some(route) = std::env::var_os(ROUTE_ENV) else {
        return Ok(());
    };
    if !Path::new(&program)
        .file_name()
        .is_some_and(|name| name.eq_ignore_ascii_case(GIT_NAME) || name.eq_ignore_ascii_case("git"))
    {
        return Ok(());
    }
    let mut args: Vec<_> = args.collect();
    let route: StagedInvocation = serde_json::from_slice(&std::fs::read(route)?)?;
    let mut git = Command::new(&route.native);
    if args.len() == 1 && args[0] == "--exec-path" {
        git.env("GIT_EXEC_PATH", &route.exec_path);
    }
    let raw_origin = match config_subcommand(&args, std::env::current_dir()?) {
        Some((start, cwd)) => route.redirect_config(&mut git, &mut args[start..], &cwd)?,
        None => None,
    };
    git.args(args);
    if let Some(origin) = raw_origin {
        return crate::exec::forward_command_output(&mut git, |stdout| origin.rewrite(stdout))
            .context("Cannot run native Git");
    }
    crate::exec::forward_command(&mut git).context("Cannot run native Git")
}

fn config_subcommand(args: &[OsString], mut cwd: PathBuf) -> Option<(usize, PathBuf)> {
    let mut items = args.iter().enumerate();
    while let Some((index, item)) = items.next() {
        match item.to_str()? {
            "config" => return Some((index + 1, cwd)),
            "-C" => {
                let (_, value) = items.next()?;
                if !value.is_empty() {
                    cwd.push(value);
                }
            }
            "-c" | "--config-env" | "--git-dir" | "--work-tree" | "--namespace" => {
                items.next()?;
            }
            "-p" | "-P" => {}
            arg if arg.starts_with("--") || arg.starts_with("-c") => {}
            _ => return None,
        }
    }
    None
}

impl StagedInvocation {
    fn redirect_config(
        &self,
        command: &mut Command,
        args: &mut [OsString],
        cwd: &Path,
    ) -> Result<Option<RawOrigin>> {
        let lookup = RawOrigin::query(args);
        let file_override = std::env::var_os("GIT_CONFIG");
        let mut scoped = file_override.is_some();
        let mut ignore_includes = false;
        if let Some(file) = file_override
            && let Some(shadow) = self.shadow_for(cwd.join(file))
        {
            command.env("GIT_CONFIG", shadow);
        }
        let mut args = args.iter_mut();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--") => break,
                Some("--no-includes") => ignore_includes = true,
                Some("--includes") => ignore_includes = false,
                Some("--global") => {
                    scoped = true;
                    if let Some(global) = std::env::var_os("GIT_CONFIG_GLOBAL") {
                        let path = cwd.join(global);
                        if let Some(global) = &self.global
                            && path == global.implicit
                        {
                            command.env("GIT_CONFIG_GLOBAL", global.explicit());
                        } else if let Some(shadow) = self.shadow_for(path) {
                            command.env("GIT_CONFIG_GLOBAL", shadow);
                        }
                    }
                }
                Some("--file" | "-f") => {
                    scoped = true;
                    if let Some(file) = args.next()
                        && let Some(shadow) = self.shadow_for(cwd.join(&*file))
                    {
                        *file = shadow.as_os_str().to_owned();
                    }
                }
                Some("--local" | "--system" | "--worktree") => scoped = true,
                Some("--blob") => {
                    scoped = true;
                    args.next();
                }
                Some("--default" | "--type") => {
                    args.next();
                }
                Some(value) => {
                    let file = value
                        .strip_prefix("--file=")
                        .or_else(|| value.strip_prefix("-f"));
                    scoped |= file.is_some() || value.starts_with("--blob=");
                    if let Some(file) = file.filter(|file| !file.is_empty())
                        && let Some(shadow) = self.shadow_for(cwd.join(file))
                    {
                        let mut option = OsString::from("--file=");
                        option.push(shadow);
                        *arg = option;
                    }
                }
                None => {}
            }
        }
        if ignore_includes
            && !scoped
            && let Some(global) = &self.global
            && std::env::var_os("GIT_CONFIG_GLOBAL").as_deref() == Some(global.implicit.as_os_str())
            && let Some(xdg) = &global.xdg
        {
            let snapshot = Self::raw_global_snapshot(global, xdg)?;
            command.env("GIT_CONFIG_GLOBAL", &snapshot);
            if let Some(lookup) = lookup {
                return self.resolve_raw_origin(global, xdg, snapshot, &lookup);
            }
        }
        Ok(None)
    }

    fn resolve_raw_origin(
        &self,
        global: &GlobalConfig,
        xdg: &Path,
        snapshot: PathBuf,
        lookup: &RawLookup,
    ) -> Result<Option<RawOrigin>> {
        let mut origins = Vec::new();
        let order = if lookup.multiple {
            [xdg, &global.home]
        } else {
            [&global.home, xdg]
        };
        for origin in order {
            if !origin.is_file() {
                continue;
            }
            let mut read = Command::new(&self.native);
            read.args(["config", "--no-includes", "--null", "--file"])
                .arg(origin)
                .arg(if lookup.multiple {
                    "--get-all"
                } else {
                    "--get"
                })
                .args(&lookup.values);
            let output = crate::exec::run_with_cancellation(
                &mut read,
                super::GIT_PROBE_TIMEOUT_SECS,
                None,
                |_, error| error.into(),
            )?
            .context("Git configuration origin lookup timed out")?;
            if output.status.success() {
                if !lookup.multiple {
                    origins.push(origin.to_owned());
                    break;
                }
                for _ in output.stdout.iter().filter(|&&byte| byte == 0) {
                    origins.push(origin.to_owned());
                }
            }
        }
        Ok((!origins.is_empty()).then_some(RawOrigin { snapshot, origins }))
    }

    fn raw_global_snapshot(global: &GlobalConfig, xdg: &Path) -> Result<PathBuf> {
        let directory = global
            .implicit
            .parent()
            .context("Missing Git staging directory")?;
        let mut raw = tempfile::NamedTempFile::new_in(directory)?;
        // Native unscoped reads still visit both global roots with include expansion disabled.
        for path in [xdg, &global.home] {
            match std::fs::read(path) {
                Ok(bytes) => {
                    raw.write_all(&bytes)?;
                    raw.write_all(b"\n")?;
                }
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(error).context("Cannot read staged Git configuration"),
            }
        }
        Ok(raw.into_temp_path().keep()?)
    }

    fn shadow_for(&self, path: PathBuf) -> Option<&Path> {
        let canonical = path.canonicalize().ok();
        let parent = path.parent()?.canonicalize().ok();
        self.files.iter().find_map(|(original, shadow)| {
            let matches = *original == path
                || canonical.as_ref().is_some_and(|path| {
                    original
                        .canonicalize()
                        .is_ok_and(|original| original == *path)
                })
                || (path.file_name() == original.file_name()
                    && parent.is_some()
                    && original.parent().and_then(|path| path.canonicalize().ok()) == parent);
            (matches && original.parent().is_some_and(Path::is_dir)).then_some(shadow.as_path())
        })
    }
}

struct RawOrigin {
    snapshot: PathBuf,
    origins: Vec<PathBuf>,
}

struct RawLookup {
    values: Vec<OsString>,
    multiple: bool,
}

impl RawOrigin {
    fn query(args: &[OsString]) -> Option<RawLookup> {
        args.iter()
            .take_while(|arg| *arg != "--")
            .any(|arg| arg == "--show-origin")
            .then_some(())?;
        if args.iter().any(|arg| arg == "--regexp") {
            return None;
        }
        let command = args
            .iter()
            .position(|arg| arg == "--get" || arg == "--get-all" || arg == "get")?;
        let multiple = args[command] == "--get-all" || args.iter().any(|arg| arg == "--all");
        let key = args[command + 1..]
            .iter()
            .find(|key| !key.as_encoded_bytes().starts_with(b"-"))?;
        let mut values = vec![key.clone()];
        if args[command] != "get"
            && let Some(pattern) = args
                .get(command + 2)
                .filter(|pattern| !pattern.as_encoded_bytes().starts_with(b"-"))
        {
            values.push(pattern.clone());
        }
        Some(RawLookup { values, multiple })
    }

    fn rewrite(self, stdout: Vec<u8>) -> Vec<u8> {
        let Some(snapshot) = self.snapshot.file_name() else {
            return stdout;
        };
        let snapshot = snapshot.as_encoded_bytes();
        let delimiter = if stdout.contains(&0) { 0 } else { b'\n' };
        let mut origins = self.origins.iter();
        let mut rewritten = Vec::with_capacity(stdout.len());
        for record in stdout.split_inclusive(|byte| *byte == delimiter) {
            let offset = if record.starts_with(b"global\t") {
                b"global\t".len()
            } else {
                0
            };
            let header = record[offset..]
                .split(|byte| *byte == b'\t' || *byte == 0)
                .next()
                .unwrap_or_default();
            let position = header
                .starts_with(b"file:")
                .then(|| {
                    header
                        .windows(snapshot.len())
                        .position(|part| part == snapshot)
                })
                .flatten();
            if let Some(position) = position
                && let Some(origin) = origins.next().and_then(|path| path.file_name())
            {
                let start = offset + position;
                rewritten.extend_from_slice(&record[..start]);
                rewritten.extend_from_slice(origin.as_encoded_bytes());
                rewritten.extend_from_slice(&record[start + snapshot.len()..]);
            } else {
                rewritten.extend_from_slice(record);
            }
        }
        rewritten
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_origin_rewriting_preserves_native_record_formats() {
        for (input, expected) in [
            (
                b"file:/stage/raw\txdg\nfile:/stage/raw\thome\n".as_slice(),
                b"file:/stage/config\txdg\nfile:/stage/.gitconfig\thome\n".as_slice(),
            ),
            (
                b"global\tfile:/stage/raw\txdg\nglobal\tfile:/stage/raw\thome\n".as_slice(),
                b"global\tfile:/stage/config\txdg\nglobal\tfile:/stage/.gitconfig\thome\n"
                    .as_slice(),
            ),
            (
                b"global\0file:/stage/raw\0xdg\0global\0file:/stage/raw\0home\0".as_slice(),
                b"global\0file:/stage/config\0xdg\0global\0file:/stage/.gitconfig\0home\0"
                    .as_slice(),
            ),
        ] {
            let origin = RawOrigin {
                snapshot: PathBuf::from("/stage/raw"),
                origins: vec![
                    PathBuf::from("/stage/config"),
                    PathBuf::from("/stage/.gitconfig"),
                ],
            };
            assert_eq!(origin.rewrite(input.to_vec()), expected);
        }
    }

    #[test]
    fn raw_origin_lookup_retains_single_multiple_and_pattern_arguments() {
        for (raw, values, multiple) in [
            (
                vec!["--show-origin", "--get", "fixture.key", "^value$"],
                vec!["fixture.key", "^value$"],
                false,
            ),
            (
                vec!["--show-origin", "--get-all", "fixture.key"],
                vec!["fixture.key"],
                true,
            ),
            (
                vec!["get", "--show-origin", "--all", "fixture.key"],
                vec!["fixture.key"],
                true,
            ),
        ] {
            let args: Vec<_> = raw.iter().map(OsString::from).collect();
            let query = RawOrigin::query(&args).unwrap();
            assert_eq!(
                query.values,
                values.iter().map(OsString::from).collect::<Vec<_>>()
            );
            assert_eq!(query.multiple, multiple);
        }
        for raw in [
            vec!["--get", "fixture.key"],
            vec!["--show-origin", "get", "--regexp", "fixture.*"],
        ] {
            assert!(
                RawOrigin::query(&raw.iter().map(OsString::from).collect::<Vec<_>>()).is_none()
            );
        }
    }

    #[test]
    fn config_routing_preserves_pager_and_directory_options() {
        let cwd = PathBuf::from("root");
        for prefix in [
            vec!["-P"],
            vec!["-p"],
            vec!["--no-pager"],
            vec!["--paginate"],
            vec!["-P", "-C", "nested", "-C", ""],
        ] {
            let expected = if prefix.contains(&"-C") {
                cwd.join("nested")
            } else {
                cwd.clone()
            };
            let mut args: Vec<OsString> = prefix.iter().map(OsString::from).collect();
            args.extend(["config", "--global", "fixture.marker", "updated"].map(OsString::from));
            assert_eq!(
                config_subcommand(&args, cwd.clone()),
                Some((prefix.len() + 1, expected)),
                "{prefix:?}"
            );
        }
    }

    #[test]
    fn config_routing_does_not_misinterpret_another_commands_arguments() {
        for raw in [
            vec!["status", "config"],
            vec!["-C"],
            vec!["-Cnested", "config"],
            vec!["-c", "config"],
        ] {
            let args: Vec<_> = raw.iter().map(OsString::from).collect();
            assert_eq!(config_subcommand(&args, PathBuf::from("root")), None);
        }
    }

    #[cfg(unix)]
    #[test]
    fn config_routing_preserves_non_utf8_directory_arguments() {
        use std::os::unix::ffi::OsStringExt;
        let directory = OsString::from_vec(b"nested-\xff".to_vec());
        let args = [
            OsString::from("-C"),
            directory.clone(),
            OsString::from("config"),
            OsString::from("--global"),
        ];
        assert_eq!(
            config_subcommand(&args, PathBuf::from("root")),
            Some((3, PathBuf::from("root").join(directory)))
        );
    }
}
