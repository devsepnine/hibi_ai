//! Receipts describe applied content, independently for each CLI target.
use crate::source::{GitCacheReadLocks, GitCacheWriteLocks};
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Revision {
    pub commit: String,
    #[serde(default)]
    pub generation: u64,
    pub digest: String,
    pub local: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub executable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<PathBuf>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setting_keys: Vec<String>,
}

pub(crate) struct Change {
    pub path: PathBuf,
    pub key: String,
    pub revision: Revision,
}

pub(crate) type Receipts = BTreeMap<String, Revision>;

pub(crate) fn path(dest: &Path) -> Result<PathBuf> {
    let home = crate::paths::require_home_dir()?;
    let cli = dest
        .strip_prefix(&home)?
        .to_str()
        .context("Invalid CLI directory")?;
    anyhow::ensure!(
        matches!(cli, ".claude" | ".codex"),
        "Unknown content target"
    );
    Ok(home.join(".hibi").join(format!("content{cli}.json")))
}

pub(crate) fn read(path: &Path) -> Result<Receipts> {
    let mut locks = GitCacheReadLocks::new()?;
    locks.protect_path(path)?;
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e.into()),
    }
}

impl Change {
    pub fn apply(
        &self,
        removed: bool,
        operation: impl FnOnce() -> Result<String>,
    ) -> Result<String> {
        let dir = self.path.parent().context("Missing receipt directory")?;
        let _cache = GitCacheWriteLocks::with_reads(
            &[&self.path],
            &[dir, &self.path.with_extension("lock")],
        )?;
        fs::create_dir_all(dir)?;
        let lock = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(self.path.with_extension("lock"))?;
        lock.lock()?;
        let mut receipts = read(&self.path)?;
        let message = operation()?;
        if !message.starts_with("[OK]") {
            return Ok(message);
        }
        if removed {
            receipts.remove(&self.key);
        } else {
            receipts.insert(self.key.clone(), self.revision.clone());
        }
        let save = || -> Result<()> {
            let mut out = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(out.as_file_mut(), &receipts)?;
            out.as_file().sync_all()?;
            out.persist(&self.path)?;
            Ok(())
        };
        save().context("Operation succeeded but could not record the content revision")?;
        Ok(message)
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use crate::exec::test_support;
    use std::cell::Cell;
    use std::os::unix::fs::symlink;

    fn revision() -> Revision {
        Revision {
            commit: "fixture".into(),
            generation: 1,
            digest: "fixture".into(),
            local: None,
            executable: None,
            destination: None,
            setting_keys: Vec::new(),
        }
    }

    #[test]
    fn unpublished_receipts_block_the_operation_and_published_receipts_preserve_other_entries()
    -> Result<()> {
        let Some((root, _)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            return test_support::run(
                "source::catalog::receipts::tests::unpublished_receipts_block_the_operation_and_published_receipts_preserve_other_entries",
                fixture.path(),
                "verify",
            );
        };
        let cache =
            crate::source::git::cache_path_for("https://example.invalid/receipt.git", None)?;
        fs::create_dir_all(cache.join(".git"))?;
        let target = cache.join("receipts.json");
        let original = serde_json::to_vec(&Receipts::from([("existing".into(), revision())]))?;
        fs::write(&target, &original)?;
        let receipt = path(&root.join(".claude"))?;
        symlink(&target, &receipt)?;
        let publisher = fs::File::options()
            .write(true)
            .create(true)
            .truncate(false)
            .open(cache.with_extension("lock"))?;
        publisher.try_lock()?;
        let pending = cache.with_extension("publication-pending");
        fs::write(&pending, "fixture")?;
        let called = Cell::new(false);
        let change = Change {
            path: receipt.clone(),
            key: "installed".into(),
            revision: revision(),
        };
        assert!(read(&receipt).is_err());
        assert!(
            change
                .apply(false, || {
                    called.set(true);
                    Ok("[OK] installed".into())
                })
                .is_err()
        );
        assert!(!called.get());
        assert!(receipt.is_symlink());
        assert_eq!(fs::read(&target)?, original);
        drop(publisher);
        assert!(read(&receipt).is_err());
        fs::remove_file(pending)?;
        assert!(read(&receipt)?.contains_key("existing"));
        change.apply(false, || {
            fs::write(root.join("installed"), "installed")?;
            Ok("[OK] installed".into())
        })?;
        assert_eq!(fs::read_to_string(root.join("installed"))?, "installed");
        let stored = read(&receipt)?;
        assert!(stored.contains_key("existing") && stored.contains_key("installed"));
        assert!(!receipt.is_symlink());
        assert_eq!(fs::read(&target)?, original);
        Ok(())
    }
}
