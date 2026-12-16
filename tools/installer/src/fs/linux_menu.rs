use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::PathBuf;

// The old GUI updater replaced the bundle but left the per-user desktop entry outside it.
pub(crate) fn migrate() -> Result<Option<PathBuf>> {
    let exe = std::env::current_exe()?;
    if !exe.ends_with("lib/hibi-ai/hibi") {
        return Ok(None);
    }
    let prefix = exe.ancestors().nth(3).context("Missing install prefix")?;
    let link = prefix.join("bin/hibi");
    if link.canonicalize().ok().as_ref() != Some(&exe) {
        return Ok(None);
    }
    let data = match std::env::var_os("XDG_DATA_HOME").map(PathBuf::from) {
        Some(dir) if dir.is_absolute() => dir,
        _ => crate::paths::require_home_dir()?.join(".local/share"),
    };
    let apps = data.join("applications");
    let entry = apps.join("hibi.desktop");
    let metadata = match entry.symlink_metadata() {
        Ok(metadata) if metadata.is_file() => metadata,
        Ok(_) => return Ok(None),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let content = fs::read_to_string(&entry)?;
    let escaped = link
        .to_string_lossy()
        .replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t");
    let expected = format!("TryExec={escaped}");
    let has = |value: &str| content.lines().any(|line| line == value);
    if !has("X-Hibi-Managed=true") || !has(&expected) || !content.contains("\nTerminal=false\n") {
        return Ok(None);
    }
    let mut staged = tempfile::NamedTempFile::new_in(&apps)?;
    staged.write_all(
        content
            .replacen("\nTerminal=false\n", "\nTerminal=true\n", 1)
            .as_bytes(),
    )?;
    staged.as_file().set_permissions(metadata.permissions())?;
    staged.persist(&entry)?;
    Ok(Some(exe))
}
