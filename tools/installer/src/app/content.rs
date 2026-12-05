//! Compare the selected target with the last revision actually applied to it.
mod files;
mod notice;
mod retired;
use super::{App, Tab};
use crate::component::{Component, InstallStatus};
use crate::fs::manifest;
use crate::fs::scanner::RETIRED;
use crate::source::catalog::{
    self, Catalog,
    receipts::{self, Change, Revision},
};
use anyhow::{Context, Result};
use std::{fs, path::Path};

fn digest(value: &impl serde::Serialize) -> Result<String> {
    Ok(manifest::content_hash(&serde_json::to_vec(value)?))
}

fn group(id: &str) -> &str {
    if id.starts_with("skills/") {
        id.match_indices('/').nth(1).map_or(id, |(i, _)| &id[..i])
    } else {
        id
    }
}

fn revision(catalog: &Catalog, digest: String) -> Revision {
    Revision {
        commit: catalog.commit.clone(),
        generation: catalog.generation,
        digest,
        local: None,
        executable: None,
        destination: None,
        setting_keys: Vec::new(),
    }
}

fn component_revision(c: &Component, catalog: &Catalog, root: &Path) -> Option<Revision> {
    let file = c
        .source_path
        .strip_prefix(root)
        .ok()?
        .to_str()?
        .replace('\\', "/");
    if let Some(setting) = &c.setting_entry {
        let hash = digest(&setting.value).ok()?;
        return Some(Revision {
            local: Some(hash.clone()),
            setting_keys: setting.keys.clone(),
            ..revision(catalog, hash)
        });
    }
    let key = c.display_name().replace('\\', "/");
    let item = catalog.items.get(group(&key))?;
    Some(Revision {
        local: Some(manifest::content_hash(&fs::read(&c.source_path).ok()?)),
        executable: item.files.get(&file).map(|f| f.mode & 0o111 != 0),
        ..revision(
            catalog,
            if c.hook_config.is_some() {
                item.sha256.clone()
            } else {
                item.files.get(&file)?.sha256.clone()
            },
        )
    })
}

fn registration_key(cli: &str, project: Option<&str>, name: &str) -> String {
    format!(
        "mcps/{name}/{}",
        if cli == ".claude" {
            project.unwrap_or("user")
        } else {
            "user"
        }
    )
}

impl App {
    pub(crate) fn content_summary(&mut self) -> Option<String> {
        #[cfg(feature = "gui")]
        {
            self.active_file_updates = Some(Default::default());
            self.workspace_update_notice = None;
        }
        match self.content_notice() {
            Ok(notice) => notice,
            Err(error) => {
                let warning = self.content_check_failed(error);
                #[cfg(feature = "gui")]
                if matches!(self.source_refresh, crate::source::Refresh::Cached) {
                    self.active_file_updates = None;
                    self.workspace_update_notice = Some(warning);
                    return None;
                }
                Some(warning)
            }
        }
    }

    fn content_check_failed(&mut self, error: anyhow::Error) -> String {
        for component in &mut self.components {
            if component.source_name == "bundled" && component.status == InstallStatus::Modified {
                component.selected = false;
            }
        }
        format!("Cannot check installed content: {error:#}")
    }

    fn official_catalog(&self) -> Result<Option<(Catalog, &Path)>> {
        if !self.source_dir.join(catalog::BASE).is_file() {
            return Ok(None);
        }
        let path = &self
            .sources
            .first()
            .context("Missing official source")?
            .path;
        Ok(Some((
            catalog::active_catalog(&self.source_dir, path)?,
            path,
        )))
    }

    pub(crate) fn content_receipt(&self, idx: usize) -> Result<Option<Change>> {
        let Some((catalog, root)) = self.official_catalog()? else {
            return Ok(None);
        };
        let (key, revision) = match self.tab {
            Tab::McpServers => {
                let Some(s) = self.mcp_servers.get(idx).filter(|s| {
                    s.source_name == "bundled" || self.is_removing && s.source_name == RETIRED
                }) else {
                    return Ok(None);
                };
                let cli = self
                    .target_cli
                    .as_ref()
                    .context("Select a CLI")?
                    .config_dir_name();
                (
                    registration_key(cli, self.local_mcp_project(), &s.def.name),
                    revision(
                        &catalog,
                        registration_digest(
                            &catalog,
                            &format!("mcps/{}", s.def.name),
                            self.is_removing,
                        )?,
                    ),
                )
            }
            Tab::Plugins => {
                let Some(p) = self.plugins.get(idx).filter(|p| {
                    p.source_name == "bundled" || self.is_removing && p.source_name == RETIRED
                }) else {
                    return Ok(None);
                };
                (
                    format!("plugins/{}", p.def.id()),
                    revision(
                        &catalog,
                        registration_digest(
                            &catalog,
                            &format!("plugins/{}", p.def.id()),
                            self.is_removing,
                        )?,
                    ),
                )
            }
            _ => {
                let Some(c) = self.components.get(idx) else {
                    return Ok(None);
                };
                let key = c.display_name().replace('\\', "/");
                if self.is_removing && c.status == InstallStatus::External {
                    (key, revision(&catalog, String::new()))
                } else {
                    let Some(mut r) = component_revision(c, &catalog, root)
                        .filter(|_| c.source_name == "bundled")
                    else {
                        return Ok(None);
                    };
                    r.destination = Some(c.dest_path.strip_prefix(&self.dest_dir)?.to_owned());
                    (key, r)
                }
            }
        };
        Ok(Some(Change {
            path: receipts::path(&self.dest_dir)?,
            key,
            revision,
        }))
    }
}

fn registration_digest(catalog: &Catalog, id: &str, removing: bool) -> Result<String> {
    if removing {
        return Ok(String::new());
    }
    catalog
        .registrations
        .get(id)
        .cloned()
        .with_context(|| format!("Missing catalog definition for {id}"))
}
