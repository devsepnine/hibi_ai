use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use sha2::{Digest, Sha256};

use super::rewrite::ConfigDocument;

pub(super) struct StagedLocalConfig {
    path: PathBuf,
    backup: PathBuf,
    baseline: ConfigDocument,
    original: Option<Vec<u8>>,
}

impl StagedLocalConfig {
    pub(super) fn new(
        staged: &Path,
        directory: &Path,
        name: &str,
        baseline: ConfigDocument,
    ) -> Result<Self> {
        let path = staged.join(".git").join(name);
        let original = optional_config_bytes(&path)?;
        let backup = directory.join(name);
        if std::fs::symlink_metadata(&path).is_ok() {
            std::fs::rename(&path, &backup)?;
        }
        std::fs::write(&path, &baseline.bytes)?;
        Ok(Self {
            path,
            backup,
            baseline,
            original,
        })
    }

    pub(super) fn restore(self) -> Result<Option<PreparedConfigWrite>> {
        let changes = self.baseline.updated(&self.path)?;
        std::fs::remove_file(&self.path)?;
        if std::fs::symlink_metadata(&self.backup).is_ok() {
            std::fs::rename(&self.backup, &self.path)?;
        }
        prepare_config_write(self.path, self.original, changes)
    }
}

pub(super) struct StagedSharedConfig {
    pub(super) path: PathBuf,
    target: PathBuf,
    baseline: ConfigDocument,
    original: Option<Vec<u8>>,
}

impl StagedSharedConfig {
    pub(super) fn route(&self) -> (PathBuf, PathBuf) {
        (self.target.clone(), self.path.clone())
    }

    pub(super) fn new(path: PathBuf, target: PathBuf, baseline: ConfigDocument) -> Result<Self> {
        let original = optional_config_bytes(&target)?;
        if original.is_some() {
            std::fs::write(&path, &baseline.bytes)?;
        }
        Ok(Self {
            path,
            target,
            baseline,
            original,
        })
    }

    pub(super) fn redirect_checkout(&mut self, original: &Path, staged: &Path) -> Result<()> {
        let target = match self.target.canonicalize() {
            Ok(target) => target,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => self.target.clone(),
            Err(error) => return Err(error.into()),
        };
        if let Ok(relative) = target.strip_prefix(original) {
            self.target = staged.join(relative);
        }
        Ok(())
    }

    pub(super) fn finish(self) -> Result<Option<PreparedConfigWrite>> {
        if self.original.is_none() && !self.path.try_exists()? {
            return Ok(None);
        }
        let changes = self.baseline.updated(&self.path)?;
        prepare_config_write(self.target, self.original, changes)
    }
}

pub(super) fn optional_config_bytes(path: &Path) -> Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => {
            Err(error).with_context(|| format!("Cannot read Git configuration {}", path.display()))
        }
    }
}

pub(in crate::source::git) struct PreparedConfigWrite {
    pub(in crate::source::git) target: PathBuf,
    pub(in crate::source::git) staged: tempfile::TempPath,
    pub(super) backup: Option<tempfile::TempPath>,
    pub(super) before: Option<[u8; 32]>,
    pub(super) after: [u8; 32],
}

impl PreparedConfigWrite {
    pub(super) fn publish(&self) -> Result<()> {
        anyhow::ensure!(
            config_digest(&self.target)? == self.before,
            "Git configuration changed during checkout: {}",
            self.target.display()
        );
        std::fs::rename(&self.staged, &self.target)
            .with_context(|| format!("Cannot publish Git configuration {}", self.target.display()))
    }
}

pub(super) fn config_digest(path: &Path) -> Result<Option<[u8; 32]>> {
    Ok(optional_config_bytes(path)?.map(|bytes| Sha256::digest(bytes).into()))
}

pub(in crate::source::git) fn prepare_config_write(
    target: PathBuf,
    original: Option<Vec<u8>>,
    changes: Option<Vec<u8>>,
) -> Result<Option<PreparedConfigWrite>> {
    let Some(updated) = changes else {
        return Ok(None);
    };
    let target = config_destination(target)?;
    anyhow::ensure!(
        optional_config_bytes(&target)? == original,
        "Git configuration changed during checkout: {}",
        target.display(),
    );
    let parent = target
        .parent()
        .context("Git configuration has no parent directory")?;
    let staged = tempfile::NamedTempFile::new_in(parent)?.into_temp_path();
    let backup = if original.is_some() {
        anyhow::ensure!(
            std::fs::metadata(&target)?.is_file(),
            "Expected a Git configuration file at {}",
            target.display()
        );
        std::fs::OpenOptions::new()
            .write(true)
            .open(&target)
            .with_context(|| format!("Git configuration is not writable: {}", target.display()))?;
        std::fs::copy(&target, &staged)?;
        let backup = tempfile::NamedTempFile::new_in(parent)?.into_temp_path();
        std::fs::copy(&target, &backup)?;
        Some(backup)
    } else {
        None
    };
    std::fs::write(&staged, &updated)?;
    let before = original.map(|bytes| Sha256::digest(bytes).into());
    anyhow::ensure!(
        backup.as_deref().map(config_digest).transpose()?.flatten() == before,
        "Git configuration changed while preparing its backup: {}",
        target.display()
    );
    Ok(Some(PreparedConfigWrite {
        target,
        staged,
        backup,
        before,
        after: Sha256::digest(updated).into(),
    }))
}

fn config_destination(mut target: PathBuf) -> Result<PathBuf> {
    for _ in 0..40 {
        match std::fs::symlink_metadata(&target) {
            Ok(metadata) if metadata.is_symlink() => {
                let link = std::fs::read_link(&target)?;
                let parent = target
                    .parent()
                    .context("Missing Git configuration parent")?;
                target = parent.join(link);
                continue;
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(error).with_context(|| {
                    format!("Cannot inspect Git configuration {}", target.display())
                });
            }
        }
        let parent = target
            .parent()
            .context("Missing Git configuration parent")?;
        return Ok(parent.canonicalize()?.join(
            target
                .file_name()
                .context("Missing Git configuration name")?,
        ));
    }
    anyhow::bail!(
        "Too many symbolic links for Git configuration {}",
        target.display()
    )
}
