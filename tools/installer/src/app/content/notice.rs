use super::{App, files, group, registration_key};
use crate::{
    fs::{manifest, scanner::RETIRED},
    mcp::McpStatus,
    plugin::PluginStatus,
    source::catalog::{self, Catalog, receipts},
};
use anyhow::{Context, Result};
use std::collections::BTreeSet;

#[derive(Default)]
struct PendingChanges {
    notes: Vec<String>,
    updates: BTreeSet<String>,
}

#[cfg(feature = "gui")]
impl PendingChanges {
    fn into_notice(mut self, active: &BTreeSet<String>) -> Option<String> {
        self.updates.extend(active.iter().cloned());
        add_updates(&mut self.notes, self.updates);
        (!self.notes.is_empty()).then(|| self.notes.join("; "))
    }
}

impl App {
    pub(crate) fn content_notice(&mut self) -> Result<Option<String>> {
        let Some((latest, root)) = self.official_catalog()? else {
            return Ok(None);
        };
        let root = root.to_owned();
        let base = catalog::read(&self.source_dir)?;
        let receipts = receipts::read(&receipts::path(&self.dest_dir)?)?;
        let legacy = manifest::recorded_install(&self.dest_dir);
        let installed_groups = self.installed_groups();
        let (mut updates, edits) = files::FileReview {
            bundle: &self.source_dir,
            root: &root,
            base: &base,
            latest: &latest,
            receipts: &receipts,
            legacy: &legacy,
        }
        .review(&mut self.components, &installed_groups)?;
        let mut parts = Vec::new();
        let retired = self.retired_files(&base, &latest, &receipts)?;
        if !retired.is_empty() {
            parts.push(format!(
                "Removed from catalog: {}",
                retired.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        let offered = catalog::pending(&latest).and_then(|offer| {
            self.workspace_changes(&base, &latest, &receipts, installed_groups, offer.as_ref())
        });
        #[cfg(feature = "gui")]
        let offered = if matches!(self.source_refresh, crate::source::Refresh::Cached) {
            self.workspace_update_notice = match offered {
                Ok(changes) => changes.into_notice(&updates),
                Err(error) => Some(self.content_check_failed(error)),
            };
            self.active_file_updates = Some(std::mem::take(&mut updates));
            Ok(PendingChanges::default())
        } else {
            offered
        };
        let offered = offered?;
        parts.extend(offered.notes);
        updates.extend(offered.updates);
        add_updates(&mut parts, updates);
        if !edits.is_empty() {
            parts.push(format!(
                "Review local edits: {}",
                edits.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        Ok((!parts.is_empty()).then(|| parts.join("; ")))
    }
    fn installed_groups(&self) -> BTreeSet<String> {
        self.components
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
            .collect()
    }

    #[cfg(feature = "gui")]
    pub(crate) fn refresh_pending_notice(&mut self) {
        let Some(updates) = &self.active_file_updates else {
            // A repaired receipt can make the previously failed file review possible.
            let selected: Vec<_> = self.components.iter().map(|c| c.selected).collect();
            if let Some(notice) = self.content_summary() {
                let status = self.status_message.get_or_insert_with(String::new);
                if !status.is_empty() {
                    status.push_str("; ");
                }
                status.push_str(&notice);
            }
            for (component, was_selected) in self.components.iter_mut().zip(selected) {
                component.selected &= was_selected;
            }
            return;
        };
        self.workspace_update_notice = self
            .current_offer_notice(updates)
            .unwrap_or_else(|error| Some(format!("Cannot check installed content: {error:#}")));
    }

    #[cfg(feature = "gui")]
    fn current_offer_notice(&self, updates: &BTreeSet<String>) -> Result<Option<String>> {
        let Some((latest, _)) = self.official_catalog()? else {
            return Ok(None);
        };
        let base = catalog::read(&self.source_dir)?;
        let receipts = receipts::read(&receipts::path(&self.dest_dir)?)?;
        let offer = catalog::pending(&latest)?;
        Ok(self
            .workspace_changes(
                &base,
                &latest,
                &receipts,
                self.installed_groups(),
                offer.as_ref(),
            )?
            .into_notice(updates))
    }

    fn workspace_changes(
        &self,
        base: &Catalog,
        latest: &Catalog,
        receipts: &receipts::Receipts,
        installed_groups: BTreeSet<String>,
        offer: Option<&Catalog>,
    ) -> Result<PendingChanges> {
        let cli = self
            .target_cli
            .as_ref()
            .context("Select a CLI")?
            .config_dir_name();
        let registrations = self.installed_registrations(cli);
        let mut changes = pending_changes(latest, offer, cli, installed_groups, &registrations);
        for (id, key) in registrations {
            if different(&key, &id, latest, receipts, base) {
                changes.updates.insert(id);
            }
        }
        Ok(changes)
    }

    fn installed_registrations(&self, cli: &str) -> Vec<(String, String)> {
        let is_official = |label: &str| matches!(label, "bundled" | RETIRED);
        // Opening the project form changes the scope before the user inventory is replaced.
        let project = if self.current_view == crate::app::View::ProjectPath {
            None
        } else {
            self.local_mcp_project()
        };
        let mut installed: Vec<_> = self
            .mcp_servers
            .iter()
            .filter(|s| is_official(&s.source_name) && s.status == McpStatus::Installed)
            .map(|s| {
                (
                    format!("mcps/{}", s.def.name),
                    registration_key(cli, project, &s.def.name),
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

fn pending_changes(
    latest: &Catalog,
    offer: Option<&Catalog>,
    cli: &str,
    installed_groups: BTreeSet<String>,
    registrations: &[(String, String)],
) -> PendingChanges {
    let mut changes = PendingChanges::default();
    let Some(offer) = offer else {
        return changes;
    };
    let target = cli.trim_start_matches('.');

    for id in installed_groups {
        if latest.items.get(&id).map(|item| &item.sha256)
            != offer.items.get(&id).map(|item| &item.sha256)
        {
            changes.updates.insert(id);
        }
    }
    for (id, _) in registrations {
        if latest.registrations.get(id) != offer.registrations.get(id) {
            changes.updates.insert(id.clone());
        }
    }
    let new = new_count(offer, latest, target);
    if new > 0 {
        changes.notes.push(format!("New in catalog: {new}"));
    }
    if new > 0 || !changes.updates.is_empty() {
        changes
            .notes
            .push("Check content updates to load changes".into());
    }
    changes
}

fn add_updates(parts: &mut Vec<String>, updates: BTreeSet<String>) {
    if !updates.is_empty() {
        parts.push(format!(
            "Content updates ({}): {}",
            updates.len(),
            updates.into_iter().collect::<Vec<_>>().join(", ")
        ));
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

#[cfg(all(test, feature = "gui"))]
mod tests {
    use super::*;

    #[test]
    #[cfg(unix)]
    fn repaired_pending_catalog_clears_only_its_workspace_warning() -> Result<()> {
        use crate::app::test_support::fresh_app;

        const FIXTURE: &str = "HIBI_TEST_PENDING_REPAIR_HOME";
        let Some(home) = std::env::var_os(FIXTURE).map(std::path::PathBuf::from) else {
            let home = tempfile::tempdir()?;
            let test = std::thread::current();
            let status = std::process::Command::new(std::env::current_exe()?)
                .args(["--exact", test.name().unwrap()])
                .env("HOME", home.path())
                .env(FIXTURE, home.path())
                .status()?;
            assert!(status.success());
            return Ok(());
        };
        assert_eq!(crate::paths::require_home_dir()?, home);
        let pending = home.join(".hibi/cache/official-content/pending.json");
        std::fs::create_dir_all(pending.parent().unwrap())?;
        std::fs::write(&pending, "{")?;
        let mut app = fresh_app();
        app.source_dir = home.join("bundle");
        app.dest_dir = home.join(".claude");
        app.target_cli = Some(crate::target::TargetCli::Claude);
        app.source_refresh = crate::source::Refresh::Cached;
        std::fs::create_dir(&app.source_dir)?;
        std::fs::write(
            app.source_dir.join(catalog::BASE),
            serde_json::to_vec(&serde_json::json!({
                "schema": 1, "generation": 1, "commit": "base", "minimum_installer": "2.5.0",
                "content_sha256": "", "items": {}, "registrations": {}
            }))?,
        )?;
        app.sources = vec![crate::source::ResolvedSource::bundled(&app.source_dir)];
        app.finish_loading(vec![], vec![], vec![], vec![]);
        let status = app.status_message.clone().unwrap();
        assert!(status.contains("Selected Claude Code"));
        assert!(!status.contains("EOF"));
        assert!(
            app.workspace_update_notice
                .as_deref()
                .unwrap()
                .contains("EOF")
        );

        std::fs::remove_file(pending)?;
        app.refresh_pending_notice();
        assert!(app.workspace_update_notice.is_none());
        assert_eq!(app.status_message.as_deref(), Some(status.as_str()));

        let receipt = receipts::path(&app.dest_dir)?;
        std::fs::write(&receipt, "{")?;
        app.finish_loading(vec![], vec![], vec![], vec![]);
        app.refresh_pending_notice();
        assert_eq!(app.status_message.as_deref(), Some(status.as_str()));
        assert!(
            app.workspace_update_notice
                .as_deref()
                .unwrap()
                .contains("EOF")
        );
        std::fs::write(receipt, "{}")?;
        app.refresh_pending_notice();
        assert!(app.workspace_update_notice.is_none());
        assert_eq!(app.status_message.as_deref(), Some(status.as_str()));
        Ok(())
    }

    #[test]
    fn installed_item_changed_in_two_catalog_revisions_is_listed_once() {
        let active = BTreeSet::from(["config/AGENTS.md".to_owned()]);
        let pending = PendingChanges {
            updates: active.clone(),
            notes: vec!["Check content updates to load changes".into()],
        };
        assert_eq!(
            pending.into_notice(&active).as_deref(),
            Some("Check content updates to load changes; Content updates (1): config/AGENTS.md")
        );
    }

    #[test]
    fn mcp_updates_follow_scope_receipts_and_pending_offers() -> Result<()> {
        use crate::app::test_support::{fresh_app, make_mcp_server};
        use crate::mcp::McpScope;
        use crate::target::TargetCli;

        let metadata = serde_json::json!({
            "schema": 1, "generation": 2, "commit": "current", "minimum_installer": "2.5.0",
            "content_sha256": "", "items": {}, "registrations": {"mcps/demo": "current"}
        });
        let catalog: Catalog = serde_json::from_value(metadata.clone())?;
        let mut offer: Catalog = serde_json::from_value(metadata)?;
        offer
            .registrations
            .insert("mcps/demo".into(), "next".into());
        let mut receipts = receipts::Receipts::new();
        receipts.insert(
            "mcps/demo/project".into(),
            crate::app::content::revision(&catalog, "previous".into()),
        );
        let mut app = fresh_app();
        app.target_cli = Some(TargetCli::Claude);
        app.mcp_project_path = "project".into();
        let mut server = make_mcp_server();
        server.status = McpStatus::Installed;
        app.mcp_servers.push(server);
        let file_updates = BTreeSet::from(["config/CLAUDE.md".into()]);
        for (view, scope, pending, expected) in [
            (
                crate::app::View::ProjectPath,
                McpScope::Local,
                None,
                "Content updates (1): config/CLAUDE.md",
            ),
            (
                crate::app::View::List,
                McpScope::Local,
                None,
                "Content updates (2): config/CLAUDE.md, mcps/demo",
            ),
            (
                crate::app::View::List,
                McpScope::User,
                Some(&offer),
                "Check content updates to load changes; Content updates (2): config/CLAUDE.md, mcps/demo",
            ),
            (
                crate::app::View::List,
                McpScope::User,
                None,
                "Content updates (1): config/CLAUDE.md",
            ),
        ] {
            app.current_view = view;
            app.mcp_scope = scope;
            let changes =
                app.workspace_changes(&catalog, &catalog, &receipts, BTreeSet::new(), pending)?;
            assert_eq!(
                changes.into_notice(&file_updates).as_deref(),
                Some(expected)
            );
        }
        Ok(())
    }
}
