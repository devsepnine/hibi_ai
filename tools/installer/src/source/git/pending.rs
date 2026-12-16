use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::transaction;

const MARKER: &[u8] = b"hibi Git cache publication v1\n";

fn marker(cache: &Path) -> PathBuf {
    let mut path = cache.as_os_str().to_owned();
    path.push(".publication-pending");
    PathBuf::from(path)
}

pub(super) fn is_pending(cache: &Path) -> bool {
    marker(cache).is_file()
}

pub(super) fn begin(cache: &Path) -> Result<PathBuf> {
    let pending = marker(cache);
    let parent = pending.parent().context("Missing Git cache directory")?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(MARKER)?;
    staged
        .persist_noclobber(&pending)
        .context("Cannot mark the Git checkout as pending")?;
    Ok(pending)
}

pub(super) fn publish(pending: &Path) -> Result<()> {
    std::fs::remove_file(pending).context("Cannot publish the Git cache")
}

pub(super) fn recover(cache: &Path) -> Result<bool> {
    let pending = marker(cache);
    if !pending.try_exists()? {
        transaction::recover(cache, true)?;
        return Ok(false);
    }
    anyhow::ensure!(
        std::fs::metadata(&pending)?.len() == MARKER.len() as u64
            && std::fs::read(&pending)? == MARKER,
        "Unexpected Git checkout marker {}",
        pending.display()
    );
    transaction::recover(cache, false)?;
    if cache.try_exists()? {
        super::remove_checkout(cache).with_context(|| {
            format!("Cannot remove unfinished Git checkout {}", cache.display())
        })?;
    }
    std::fs::remove_file(&pending).with_context(|| {
        format!(
            "Cannot clear unfinished checkout marker {}",
            pending.display()
        )
    })?;
    Ok(true)
}
