use std::collections::HashSet;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::publish::{PreparedConfigWrite, config_digest};

#[derive(Serialize, Deserialize)]
struct Transaction {
    lock_owner: String,
    entries: Vec<Entry>,
}

#[derive(Serialize, Deserialize)]
struct Entry {
    target: PathBuf,
    staged: PathBuf,
    backup: Option<PathBuf>,
    before: Option<[u8; 32]>,
    after: [u8; 32],
}

pub(in crate::source::git) fn record_path(cache: &Path) -> PathBuf {
    cache.with_extension("configuration-pending")
}

pub(in crate::source::git) fn publish(
    cache: &Path,
    writes: &mut [PreparedConfigWrite],
    finish: impl FnOnce() -> Result<()>,
) -> Result<()> {
    if writes.is_empty() {
        return finish();
    }
    let transaction =
        Transaction::begin(cache, writes).context("Cannot publish the Git cache configuration")?;
    let result = (|| {
        for entry in &transaction.entries {
            entry.lock(&transaction.lock_owner)?;
        }
        for write in writes {
            write.publish()?;
            #[cfg(test)]
            crate::exec::test_support::pause("git-config")?;
        }
        finish()
    })();
    if let Err(error) = result {
        if let Err(recovery) = transaction.finish(cache, false) {
            anyhow::bail!("{error:#}. Cannot recover Git configuration: {recovery:#}");
        }
        return Err(error);
    }
    // Publication is already visible. A later sync can retry cleanup if it was interrupted.
    let _ = transaction.finish(cache, true);
    Ok(())
}

pub(in crate::source::git) fn recover(cache: &Path, committed: bool) -> Result<()> {
    let record = record_path(cache);
    let serialized = match fs::read(&record) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).context("Cannot read Git configuration publication record");
        }
    };
    let transaction: Transaction = serde_json::from_slice(&serialized)
        .context("Invalid Git configuration publication record")?;
    transaction.finish(cache, committed)
}

impl Transaction {
    fn begin(cache: &Path, writes: &mut [PreparedConfigWrite]) -> Result<Self> {
        let parent = cache.parent().context("Missing Git cache directory")?;
        let mut targets = HashSet::new();
        for write in writes.iter() {
            anyhow::ensure!(
                targets.insert(&write.target),
                "Multiple changes target the same Git configuration: {}",
                write.target.display()
            );
        }
        let mut staged_record = tempfile::NamedTempFile::new_in(parent)?;
        let token = staged_record
            .path()
            .file_name()
            .and_then(|name| name.to_str())
            .context("Missing Git publication identity")?;
        let transaction = Self {
            lock_owner: format!("hibi Git config publication {token}\n"),
            entries: writes
                .iter()
                .map(|write| Entry {
                    target: write.target.clone(),
                    staged: write.staged.to_path_buf(),
                    backup: write.backup.as_deref().map(Path::to_path_buf),
                    before: write.before,
                    after: write.after,
                })
                .collect(),
        };
        serde_json::to_writer(staged_record.as_file_mut(), &transaction)?;
        staged_record.as_file().sync_all()?;
        staged_record
            .persist_noclobber(record_path(cache))
            .context("Cannot record the pending Git configuration publication")?;
        for write in writes {
            write.staged.disable_cleanup(true);
            if let Some(backup) = &mut write.backup {
                backup.disable_cleanup(true);
            }
        }
        Ok(transaction)
    }

    fn finish(&self, cache: &Path, committed: bool) -> Result<()> {
        for entry in self.entries.iter().rev() {
            entry.finish(&self.lock_owner, committed).with_context(|| {
                format!(
                    "Cannot recover Git configuration {}",
                    entry.target.display()
                )
            })?;
        }
        remove_if_present(&record_path(cache))?;
        Ok(())
    }
}

impl Entry {
    fn lock_path(&self) -> PathBuf {
        let mut lock = self.target.as_os_str().to_owned();
        lock.push(".lock");
        PathBuf::from(lock)
    }

    fn lock(&self, owner: &str) -> Result<()> {
        let parent = self
            .target
            .parent()
            .context("Missing Git configuration directory")?;
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(owner.as_bytes())?;
        staged
            .persist_noclobber(self.lock_path())
            .with_context(|| format!("Cannot lock Git configuration {}", self.target.display()))?;
        Ok(())
    }

    fn finish(&self, owner: &str, committed: bool) -> Result<()> {
        let lock = self.lock_path();
        let owns_lock = fs::symlink_metadata(&lock)
            .is_ok_and(|metadata| metadata.is_file() && metadata.len() == owner.len() as u64)
            && fs::read(&lock).is_ok_and(|contents| contents == owner.as_bytes());
        if owns_lock && !committed && !self.staged.try_exists()? {
            self.restore()?;
        }
        if owns_lock {
            remove_if_present(&lock)?;
        }
        remove_if_present(&self.staged)?;
        if let Some(backup) = &self.backup {
            remove_if_present(backup)?;
        }
        Ok(())
    }

    fn restore(&self) -> Result<()> {
        let current = config_digest(&self.target)?;
        if current == self.before {
            return Ok(());
        }
        anyhow::ensure!(
            current == Some(self.after),
            "File changed after the interrupted Git configuration publication"
        );
        if let Some(backup) = &self.backup {
            anyhow::ensure!(
                config_digest(backup)? == self.before,
                "Git configuration backup changed"
            );
            fs::rename(backup, &self.target)?;
        } else {
            fs::remove_file(&self.target)?;
        }
        Ok(())
    }
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error).with_context(|| format!("Cannot remove {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::git::{config_stage::prepare_config_write, pending};

    #[test]
    fn recovery_restores_existing_and_newly_created_settings() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let cache = directory.path().join("cache");
        let existing = directory.path().join("existing");
        let created = directory.path().join("created");
        fs::write(&existing, b"before")?;
        let mut writes = [
            prepare_config_write(
                existing.clone(),
                Some(b"before".to_vec()),
                Some(b"after".to_vec()),
            )?
            .unwrap(),
            prepare_config_write(created.clone(), None, Some(b"new".to_vec()))?.unwrap(),
        ];
        pending::begin(&cache)?;
        let journal = Transaction::begin(&cache, &mut writes)?;
        for entry in &journal.entries {
            entry.lock(&journal.lock_owner)?;
        }
        for write in &writes {
            write.publish()?;
        }
        assert!(pending::recover(&cache)?);
        assert_eq!(fs::read(existing)?, b"before");
        assert!(!created.exists());
        assert!(!record_path(&cache).exists());
        assert!(!pending::recover(&cache)?);
        Ok(())
    }

    #[test]
    fn publication_leaves_an_existing_git_lock_and_its_target_alone() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let cache = directory.path().join("cache");
        let first = directory.path().join("first");
        let blocked = directory.path().join("blocked");
        let foreign_lock = blocked.with_extension("lock");
        fs::write(&foreign_lock, b"other writer")?;
        let mut writes = [
            prepare_config_write(first.clone(), None, Some(b"first".to_vec()))?.unwrap(),
            prepare_config_write(blocked.clone(), None, Some(b"blocked".to_vec()))?.unwrap(),
        ];
        let marker = pending::begin(&cache)?;
        let error = publish(&cache, &mut writes, || pending::publish(&marker)).unwrap_err();
        assert!(error.to_string().contains("Cannot lock Git configuration"));
        assert!(!first.exists());
        assert!(!first.with_extension("lock").exists());
        assert!(!blocked.exists());
        assert_eq!(fs::read(foreign_lock)?, b"other writer");
        assert!(!record_path(&cache).exists());
        Ok(())
    }

    #[test]
    fn recovery_preserves_settings_if_the_cache_was_published() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let cache = directory.path().join("cache");
        let target = directory.path().join("config");
        fs::write(&target, b"before")?;
        let mut writes = [prepare_config_write(
            target.clone(),
            Some(b"before".to_vec()),
            Some(b"after".to_vec()),
        )?
        .unwrap()];
        let marker = pending::begin(&cache)?;
        let journal = Transaction::begin(&cache, &mut writes)?;
        journal.entries[0].lock(&journal.lock_owner)?;
        writes[0].publish()?;
        pending::publish(&marker)?;
        assert!(!pending::recover(&cache)?);
        assert_eq!(fs::read(&target)?, b"after");
        assert!(!journal.entries[0].lock_path().exists());
        assert!(!record_path(&cache).exists());
        Ok(())
    }
}
