pub mod diff;
pub mod installer;
pub mod manifest;
pub mod scanner;
#[cfg(feature = "gui")]
pub(crate) mod update;

use crate::target::TargetCli;
use anyhow::Result;
use std::process::{Command, Stdio};

fn is_system_entry(name: &std::ffi::OsStr, is_dir: bool) -> bool {
    let name = name.as_encoded_bytes();
    let metadata: &[&[u8]] = if is_dir {
        &[
            b"__MACOSX",
            b".AppleDouble",
            b".Spotlight-V100",
            b".Trashes",
            b".fseventsd",
            b".TemporaryItems",
        ]
    } else {
        &[
            b".DS_Store",
            b".localized",
            b"Icon\r",
            b"Thumbs.db",
            b"desktop.ini",
        ]
    };
    name.eq_ignore_ascii_case(b".git")
        || metadata
            .iter()
            .any(|entry| name.eq_ignore_ascii_case(entry))
}

/// Read registrations immediately before a Codex add, which can replace an entire existing entry.
pub(crate) fn codex_mcp_names() -> Result<Vec<String>> {
    #[derive(serde::Deserialize)]
    struct Entry {
        name: String,
    }
    let mut command = create_cli_command(TargetCli::Codex);
    command.args(["mcp", "list", "--json"]);
    let stdout = mcp_list_output(&mut command, "codex mcp list --json")?;
    let entries: Vec<Entry> = serde_json::from_slice(&stdout).map_err(|error| {
        anyhow::anyhow!(
            "Invalid Codex MCP list at line {}, column {}. Check `codex mcp list --json`.",
            error.line(),
            error.column()
        )
    })?;
    Ok(entries.into_iter().map(|entry| entry.name).collect())
}

fn mcp_list_output(command: &mut Command, invocation: &str) -> Result<Vec<u8>> {
    let output = run_with_timeout(command, 30)?;
    // CLI diagnostics can quote a configuration line containing an authorization header.
    anyhow::ensure!(
        output.status.success(),
        "MCP lookup failed ({}). Run `{invocation}` to inspect the client configuration.",
        output.status
    );
    Ok(output.stdout)
}

/// Normalize CRLF in text while keeping binary payloads byte-exact.
pub(crate) fn normalize_line_endings(content: &[u8]) -> Vec<u8> {
    if content.contains(&0) || std::str::from_utf8(content).is_err() {
        return content.to_vec();
    }
    content
        .iter()
        .enumerate()
        .filter_map(|(i, &byte)| {
            (byte != b'\r' || content.get(i + 1) != Some(&b'\n')).then_some(byte)
        })
        .collect()
}

/// Application version string, derived from Cargo.toml at compile time.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// Create a Command to run CLI (Claude or Codex).
///
/// On Unix, the bare name is resolved through PATH by execvp.
///
/// On Windows, Rust's `Command::new` invokes `CreateProcessW`, which
/// only auto-appends `.exe` when no extension is given — it does NOT
/// honor PATHEXT to also try `.cmd` / `.bat` / `.ps1`. npm-installed
/// CLIs ship as `.cmd` shims (e.g. `%APPDATA%\npm\claude.cmd`), so the
/// bare name silently fails to resolve them. Probe PATH manually
/// for `.exe` (native install) before `.cmd` / `.bat` (npm shim) so
/// native installs win when both formats are present, and npm installs
/// still resolve when only the shim exists.
///
/// stdin is set to null to prevent blocking on interactive prompts.
pub fn create_cli_command(target_cli: TargetCli) -> Command {
    let cli_name = match target_cli {
        TargetCli::Claude => "claude",
        TargetCli::Codex => "codex",
    };
    let mut cmd = Command::new(resolve_cli_program(cli_name));
    cmd.stdin(Stdio::null());
    cmd
}

/// Resolve the OS-appropriate program name for a CLI.
///
/// On Windows, returns the absolute path to the first existing file
/// matching `<cli_name>.exe`, `<cli_name>.cmd`, or `<cli_name>.bat`
/// in any PATH directory. Returns the bare name when no candidate is
/// found, preserving the original "spawn fails with not-found" error
/// path so callers can surface a clear "CLI not found in PATH" hint.
///
/// On Unix, first walks `PATH` (mirroring `execvp`), then probes a list
/// of well-known install locations whose presence is independent of the
/// shell rc state — Claude Code's official `install.sh` writes the binary
/// to `~/.claude/local/bin` but only adds it to `PATH` via `.zshrc`, so a
/// terminal that did not source the rc file misses it. Homebrew /
/// npm-global / volta-style locations are probed for the same reason.
/// Returns the bare name when nothing is found, so the caller's
/// `enrich_spawn_error` path still surfaces the "not in PATH" message.
fn resolve_cli_program(cli_name: &str) -> std::ffi::OsString {
    #[cfg(windows)]
    {
        if let Some(path) = std::env::var_os("PATH") {
            // Per-directory: prefer .exe (matches CreateProcess default
            // when an extension is absent) before .cmd / .bat (npm-shim
            // style). This keeps native installs winning when both
            // formats exist in the same directory.
            for dir in std::env::split_paths(&path) {
                for ext in [".exe", ".cmd", ".bat"] {
                    let candidate = dir.join(format!("{}{}", cli_name, ext));
                    if candidate.is_file() {
                        return candidate.into_os_string();
                    }
                }
            }
        }
        cli_name.into()
    }
    #[cfg(not(windows))]
    {
        // 1) PATH walk — same lookup execvp would perform, done up front
        //    so we know whether to attempt the fallback.
        if let Some(path) = std::env::var_os("PATH") {
            for dir in std::env::split_paths(&path) {
                let candidate = dir.join(cli_name);
                if candidate.is_file() {
                    return candidate.into_os_string();
                }
            }
        }

        // 2) Known install locations. Order is "most likely first" so a
        //    real binary wins before a stale homebrew leftover. Each entry
        //    only enters the probe if HOME is set / the path is valid.
        let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
        let fallbacks: [Option<std::path::PathBuf>; 6] = [
            home.as_ref()
                .map(|h| h.join(".claude/local/bin").join(cli_name)),
            Some(std::path::PathBuf::from("/opt/homebrew/bin").join(cli_name)),
            Some(std::path::PathBuf::from("/usr/local/bin").join(cli_name)),
            home.as_ref()
                .map(|h| h.join(".npm-global/bin").join(cli_name)),
            home.as_ref().map(|h| h.join(".local/bin").join(cli_name)),
            home.as_ref().map(|h| h.join(".bun/bin").join(cli_name)),
        ];
        for candidate in fallbacks.into_iter().flatten() {
            if candidate.is_file() {
                return candidate.into_os_string();
            }
        }
        cli_name.into()
    }
}

/// Public docs URL surfaced in ENOENT hints. Centralised so a future
/// rename of the upstream doc site only touches one line.
const CLI_INSTALL_DOCS_URL: &str = "https://docs.claude.com/en/docs/claude-code/setup";

/// Convert a spawn error into a message users can act on.
///
/// Rust surfaces a missing PATH binary as `No such file or directory (os error 2)`,
/// which gives no clue that the actual problem is a missing CLI. When the spawn
/// error is `ErrorKind::NotFound`, attach the program name and a `type -a` hint
/// as the *outer* context while keeping the original `io::Error` in the chain.
/// Callers that just `Display` the error see the helpful message; future
/// callers that want to branch on `ErrorKind` can still `downcast_ref`.
pub(crate) fn enrich_spawn_error(command: &Command, err: std::io::Error) -> anyhow::Error {
    if err.kind() == std::io::ErrorKind::NotFound {
        let program = command.get_program();
        let name = std::path::Path::new(program)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("CLI")
            .to_string();
        anyhow::Error::from(err).context(format!(
            "'{name}' CLI not found in PATH. Install it (e.g. {CLI_INSTALL_DOCS_URL}) and verify with `type -a {name}` from the same terminal before retrying."
        ))
    } else {
        anyhow::Error::from(err).context("Failed to launch process")
    }
}

/// Run a CLI command with a timeout through the shared runner, turning a
/// missing binary into an install hint and a timeout into an error.
pub(crate) fn run_with_timeout(
    command: &mut Command,
    timeout_secs: u64,
) -> Result<std::process::Output> {
    crate::exec::run_with_timeout(command, timeout_secs, enrich_spawn_error)?
        .ok_or_else(|| anyhow::anyhow!("Command timed out after {}s", timeout_secs))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_mcp_inventory_does_not_replay_cli_diagnostics() {
        let mut cmd = Command::new(std::env::current_exe().unwrap());
        cmd.arg("--synthetic-private-config-value");
        let error = mcp_list_output(&mut cmd, "codex mcp list --json")
            .unwrap_err()
            .to_string();
        assert!(error.contains("codex mcp list --json"));
        assert!(!error.contains("synthetic-private-config-value"));
    }

    #[test]
    #[cfg(not(windows))]
    fn unix_resolve_falls_back_to_bare_name_when_missing() {
        // Name that cannot exist in PATH or any known install location.
        let unlikely = "hibi_test_nonexistent_cli_xyz";
        let resolved = resolve_cli_program(unlikely);
        assert_eq!(resolved, std::ffi::OsString::from(unlikely));
    }

    #[test]
    #[cfg(not(windows))]
    fn unix_resolve_finds_binary_in_path() {
        // Write a fake executable into a temp dir, prepend PATH, and
        // verify resolution returns its absolute path (PATH walk wins
        // before the known-location fallback list).
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join("hibi_resolve_unix_test");
        let _ = std::fs::create_dir_all(&dir);
        let bin = dir.join("hibitestbin");
        std::fs::write(&bin, b"#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        let prev_path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths: Vec<std::path::PathBuf> = std::env::split_paths(&prev_path).collect();
        paths.insert(0, dir.clone());
        let new_path = std::env::join_paths(paths).unwrap();
        unsafe {
            std::env::set_var("PATH", &new_path);
        }

        let resolved = resolve_cli_program("hibitestbin");

        unsafe {
            std::env::set_var("PATH", &prev_path);
        }
        let _ = std::fs::remove_file(&bin);

        assert_eq!(resolved, bin.into_os_string());
    }

    #[test]
    fn enrich_spawn_error_rewrites_not_found() {
        let cmd = Command::new("definitely_not_a_real_cli_xyz");
        let err = std::io::Error::from(std::io::ErrorKind::NotFound);
        let enriched = enrich_spawn_error(&cmd, err);
        let msg = format!("{}", enriched);
        assert!(msg.contains("definitely_not_a_real_cli_xyz"));
        assert!(msg.contains("not found in PATH"));
        assert!(msg.contains("type -a"));
        assert!(!msg.contains("os error 2"));
    }

    #[test]
    fn enrich_spawn_error_preserves_other_errors() {
        let cmd = Command::new("claude");
        let err = std::io::Error::from(std::io::ErrorKind::PermissionDenied);
        let enriched = enrich_spawn_error(&cmd, err);
        let msg = format!("{}", enriched);
        assert!(msg.contains("Failed to launch process"));
        assert!(!msg.contains("not found in PATH"));
    }

    #[test]
    fn enrich_spawn_error_keeps_io_error_in_chain() {
        // Callers that want to branch on `io::ErrorKind` must still be
        // able to downcast through the chain — `.context()` keeps the
        // original `io::Error` as the root, unlike a fresh `anyhow!()`.
        let cmd = Command::new("definitely_not_a_real_cli_xyz");
        let err = std::io::Error::from(std::io::ErrorKind::NotFound);
        let enriched = enrich_spawn_error(&cmd, err);

        let io_err = enriched
            .chain()
            .find_map(|e| e.downcast_ref::<std::io::Error>())
            .expect("io::Error should remain reachable in the error chain");
        assert_eq!(io_err.kind(), std::io::ErrorKind::NotFound);
    }

    #[test]
    #[cfg(windows)]
    fn windows_resolve_falls_back_to_bare_name_when_missing() {
        // A name very unlikely to exist anywhere in PATH.
        let unlikely = "hibi_test_nonexistent_cli_xyz";
        let resolved = resolve_cli_program(unlikely);
        assert_eq!(resolved, std::ffi::OsString::from(unlikely));
    }

    #[test]
    #[cfg(windows)]
    fn windows_resolve_finds_shim_in_path() {
        // Write a fake `.cmd` shim into a temp dir, point PATH at it,
        // and verify resolution returns the absolute path.
        let dir = std::env::temp_dir().join("hibi_resolve_test");
        let _ = std::fs::create_dir_all(&dir);
        let shim = dir.join("hibitestshim.cmd");
        std::fs::write(&shim, b"@echo off\r\n").unwrap();

        let prev_path = std::env::var_os("PATH").unwrap_or_default();
        let mut paths: Vec<std::path::PathBuf> = std::env::split_paths(&prev_path).collect();
        paths.insert(0, dir.clone());
        let new_path = std::env::join_paths(paths).unwrap();
        // Safety: tests are single-threaded inside this module by default;
        // restore PATH after the assertion.
        unsafe {
            std::env::set_var("PATH", &new_path);
        }

        let resolved = resolve_cli_program("hibitestshim");

        unsafe {
            std::env::set_var("PATH", &prev_path);
        }
        let _ = std::fs::remove_file(&shim);

        assert_eq!(resolved, shim.into_os_string());
    }
}
