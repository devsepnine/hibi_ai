use super::{App, files, group, registration_key};
use crate::{
    fs::{manifest, scanner::RETIRED},
    mcp::McpStatus,
    plugin::PluginStatus,
    source::catalog::{self, Catalog, receipts},
};
use anyhow::{Context, Result};
use std::collections::BTreeSet;

impl App {
    pub(crate) fn content_notice(&mut self) -> Result<Option<String>> {
        let Some((latest, root)) = self.official_catalog()? else {
            return Ok(None);
        };
        let root = root.to_owned();
        let base = catalog::read(&self.source_dir)?;
        let receipts = receipts::read(&receipts::path(&self.dest_dir)?)?;
        let legacy = manifest::recorded_install(&self.dest_dir);
        let installed_groups: BTreeSet<_> = self
            .components
            .iter()
            .filter(|c| {
                c.source_name == "bundled"
                    && c.dest_path.is_file()
                    && c.setting_entry
                        .as_ref()
                        .is_none_or(|setting| setting.current.is_some())
            })
            .map(|c| {
                if c.setting_entry.is_some() {
                    "config/settings.json".to_owned()
                } else {
                    group(&c.display_name().replace('\\', "/")).to_owned()
                }
            })
            .collect();
        let (mut updates, edits) = files::FileReview {
            bundle: &self.source_dir,
            root: &root,
            base: &base,
            latest: &latest,
            receipts: &receipts,
            legacy: &legacy,
        }
        .review(&mut self.components, &installed_groups)?;
        let cli = self
            .target_cli
            .as_ref()
            .context("Select a CLI")?
            .config_dir_name();

        let registrations = self.installed_registrations(cli);
        for (id, key) in &registrations {
            if different(key, id, &latest, &receipts, &base) {
                updates.insert(id.clone());
            }
        }
        let mut parts = Vec::new();
        let retired = self.retired_files(&base, &latest, &receipts)?;
        if !retired.is_empty() {
            parts.push(format!(
                "Removed from catalog: {}",
                retired.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if let Some(offer) = catalog::pending(&latest)? {
            let target = cli.trim_start_matches('.');
            let mut offered = BTreeSet::new();
            for id in installed_groups {
                if latest.items.get(&id).map(|item| &item.sha256)
                    != offer.items.get(&id).map(|item| &item.sha256)
                {
                    offered.insert(id);
                }
            }
            for (id, _) in registrations {
                if latest.registrations.get(&id) != offer.registrations.get(&id) {
                    offered.insert(id);
                }
            }
            let new = new_count(&offer, &latest, target);
            if new > 0 {
                parts.push(format!("New in catalog: {new}"));
            }
            if new > 0 || !offered.is_empty() {
                parts.push("Check content updates to load changes".into());
            }
            updates.extend(offered);
        }
        if !updates.is_empty() {
            parts.push(format!(
                "Content updates ({}): {}",
                updates.len(),
                updates.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if !edits.is_empty() {
            parts.push(format!(
                "Review local edits: {}",
                edits.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        Ok((!parts.is_empty()).then(|| parts.join("; ")))
    }
    fn installed_registrations(&self, cli: &str) -> Vec<(String, String)> {
        let is_official = |label: &str| matches!(label, "bundled" | RETIRED);
        let mut installed: Vec<_> = self
            .mcp_servers
            .iter()
            .filter(|s| is_official(&s.source_name) && s.status == McpStatus::Installed)
            .map(|s| {
                (
                    format!("mcps/{}", s.def.name),
                    registration_key(cli, self.local_mcp_project(), &s.def.name),
                )
            })
            .collect();
        if cli == ".claude" {
            installed.extend(
                self.plugins
                    .iter()
                    .filter(|p| is_official(&p.source_name) && p.status == PluginStatus::Installed)
                    .map(|p| {
                        let id = format!("plugins/{}", p.def.id());
                        (id.clone(), id)
                    }),
            );
        }
        installed
    }
}

fn new_count(offer: &Catalog, latest: &Catalog, target: &str) -> usize {
    let items = offer
        .items
        .iter()
        .filter(|(id, item)| {
            !id.starts_with("mcps/")
                && !id.starts_with("plugins/")
                && item.targets.iter().any(|t| t == target)
                && !latest.items.contains_key(*id)
        })
        .count();
    items
        + offer
            .registrations
            .keys()
            .filter(|id| {
                (!id.starts_with("plugins/") || target == "claude")
                    && !latest.registrations.contains_key(*id)
            })
            .count()
}

fn different(
    key: &str,
    id: &str,
    latest: &Catalog,
    receipts: &receipts::Receipts,
    baseline: &Catalog,
) -> bool {
    if receipts
        .get(key)
        .is_some_and(|r| r.generation > latest.generation)
    {
        return false;
    }
    let previous = receipts
        .get(key)
        .map(|r| &r.digest)
        .or_else(|| baseline.registrations.get(id));
    previous.is_some() && previous != latest.registrations.get(id)
}
