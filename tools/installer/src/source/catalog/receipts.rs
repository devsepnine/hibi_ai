//! Receipts describe applied content, independently for each CLI target.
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
