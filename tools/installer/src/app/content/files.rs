use super::{component_revision, digest, group};
use crate::{
    component::{Component, InstallStatus, ListedFile},
    fs::manifest,
    source::catalog::{Catalog, receipts::Receipts},
};
use anyhow::{Context, Result};
use std::{collections::BTreeSet, fs, path::Path};

pub(super) struct FileReview<'a> {
    pub bundle: &'a Path,
    pub root: &'a Path,
    pub base: &'a Catalog,
    pub latest: &'a Catalog,
    pub receipts: &'a Receipts,
    pub legacy: &'a manifest::InstallRecord,
}

impl FileReview<'_> {
    pub fn review(
        &self,
        components: &mut [Component],
        installed_groups: &BTreeSet<String>,
    ) -> Result<(BTreeSet<String>, BTreeSet<String>)> {
        let Self {
            bundle,
            root,
            base,
            latest,
            receipts,
            legacy,
        } = *self;
        let mut updates = BTreeSet::new();
        let mut edits = BTreeSet::new();
        for c in components {
            let key = c.display_name().replace('\\', "/");
            let id = if c.setting_entry.is_some() {
                "config/settings.json"
            } else {
                group(&key)
            };
            let old = receipts.get(&key);
            if old.is_some_and(|r| r.generation > latest.generation) && c.source_name == "bundled" {
                c.selected = false;
                continue;
            }
            if c.status == InstallStatus::External {
                if old.is_some()
                    || legacy.ids.contains(&key)
                    || base
                        .items
                        .get(id)
                        .is_some_and(|i| i.files.contains_key(&key))
                {
                    updates.insert(id.to_owned());
                }
                continue;
            }
            if c.source_name != "bundled"
                || !matches!(
                    c.status,
                    InstallStatus::Modified | InstallStatus::New | InstallStatus::Unchanged
                )
            {
                continue;
            }
            if c.status == InstallStatus::New && c.setting_entry.is_none() {
                c.listed_file = Some(ListedFile::Missing);
            }
            #[cfg(unix)]
            let (upstream_mode_changed, local_mode_changed) = self.review_mode(c, &key, id)?;
            #[cfg(not(unix))]
            let (upstream_mode_changed, local_mode_changed) = (false, false);
            if upstream_mode_changed {
                c.status = InstallStatus::Modified;
                if !(c.selection_overridden
                    || c.component_type == crate::component::ComponentType::ConfigFile
                        && c.name == "CLAUDE.md")
                {
                    c.selected = true;
                }
                updates.insert(id.to_owned());
            }
            if local_mode_changed {
                c.selected = false;
                edits.insert(id.to_owned());
            }
            if c.status == InstallStatus::Unchanged && c.hook_config.is_none() {
                continue;
            }
            if c.status == InstallStatus::New && !installed_groups.contains(id) {
                continue;
            }
            let Some(revision) = component_revision(c, latest, root) else {
                continue;
            };
            let path = c
                .source_path
                .strip_prefix(root)?
                .to_str()
                .context("Invalid content path")?
                .replace('\\', "/");
            let base_item = base.items.get(id);
            let original = base_item.and_then(|i| i.files.get(&path));
            let prev = old.map(|r| r.digest.as_str()).or_else(|| {
                if c.hook_config.is_some() {
                    base_item.map(|i| i.sha256.as_str())
                } else {
                    original.map(|f| f.sha256.as_str())
                }
            });
            let known_local = old
                .and_then(|r| r.local.clone())
                .or_else(|| legacy.hashes.get(&key).cloned());
            if c.status == InstallStatus::New {
                if old.is_none()
                    && (key.starts_with("skills/") && original.is_none()
                        || c.setting_entry.is_some() && self.base_setting(c).is_none())
                {
                    updates.insert(id.to_owned());
                }
                continue;
            }
            let local = if let Some(setting) = &c.setting_entry {
                setting.current.as_ref().map(digest).transpose()?
            } else {
                let hash = manifest::content_hash(&fs::read(&c.dest_path)?);
                c.listed_file = Some(ListedFile::Hash(hash.clone()));
                Some(hash)
            };
            let base_local = known_local.or_else(|| {
                if c.setting_entry.is_some() {
                    self.base_setting(c)
                } else {
                    fs::read(bundle.join(&path))
                        .ok()
                        .map(|b| manifest::content_hash(&b))
                }
            });
            let changed = if c.setting_entry.is_some() {
                old.map(|r| r.digest.as_str()).or(base_local.as_deref()) != Some(&revision.digest)
            } else {
                prev != Some(&revision.digest)
                    || (c.status == InstallStatus::Modified && base_local == local)
            };
            if changed {
                updates.insert(id.to_owned());
                if c.hook_config.is_some() && c.status == InstallStatus::Unchanged {
                    c.status = InstallStatus::Modified;
                    if !c.selection_overridden {
                        c.selected = c.is_install_eligible();
                    }
                }
            }
            if local != revision.local && (base_local.is_none() || local != base_local) {
                c.selected = false;
                edits.insert(id.to_owned());
            }
        }
        Ok((updates, edits))
    }

    fn base_setting(&self, component: &Component) -> Option<String> {
        let setting = component.setting_entry.as_ref()?;
        let json: serde_json::Value =
            serde_json::from_slice(&fs::read(self.bundle.join("settings.json")).ok()?).ok()?;
        let mut value = &json;
        for key in &setting.keys {
            value = value.get(key)?;
        }
        digest(value).ok()
    }

    #[cfg(unix)]
    fn review_mode(&self, c: &Component, key: &str, id: &str) -> Result<(bool, bool)> {
        use std::os::unix::fs::PermissionsExt;
        // The installer always makes shell scripts and the statusline executable.
        if c.status == InstallStatus::New
            || c.setting_entry.is_some()
            || c.hook_config.is_some()
            || c.component_type == crate::component::ComponentType::Statusline
            || c.source_path.extension().is_some_and(|ext| ext == "sh")
        {
            return Ok((false, false));
        }
        let name = c
            .source_path
            .strip_prefix(self.root)?
            .to_string_lossy()
            .replace('\\', "/");
        let executable = |catalog: &Catalog| {
            catalog
                .items
                .get(id)?
                .files
                .get(&name)
                .map(|f| f.mode & 0o111 != 0)
        };
        let previous = self
            .receipts
            .get(key)
            .and_then(|r| r.executable)
            .or_else(|| executable(self.base));
        let local = Some(fs::metadata(&c.dest_path)?.permissions().mode() & 0o111 != 0);
        let wanted = executable(self.latest);
        Ok((
            wanted != local && wanted != previous,
            wanted != local && local != previous,
        ))
    }
}
