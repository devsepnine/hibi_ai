use crate::source::GitCacheReadLocks;

use super::App;
use crate::{
    component::InstallStatus,
    fs,
    source::catalog::{Catalog, receipts::Receipts},
};
use anyhow::Result;
use std::{collections::BTreeSet, path::Component};

impl App {
    pub(super) fn retired_files(
        &self,
        base: &Catalog,
        latest: &Catalog,
        receipts: &Receipts,
    ) -> Result<BTreeSet<String>> {
        let mut removed = BTreeSet::new();
        let present: BTreeSet<_> = self
            .components
            .iter()
            .filter(|c| c.status != InstallStatus::External)
            .map(|c| c.display_name().replace('\\', "/"))
            .collect();
        let mut consider = |key: &str| {
            if !present.contains(key) {
                removed.insert(key.to_owned());
            }
        };
        for (key, previous) in receipts {
            let Some(path) = &previous.destination else {
                continue;
            };
            if present.contains(key)
                || previous.generation > latest.generation
                || !path
                    .components()
                    .all(|part| matches!(part, Component::Normal(_)))
            {
                continue;
            }
            let path = self.dest_dir.join(path);
            if !path.is_file() {
                continue;
            }
            if !previous.setting_keys.is_empty() {
                let doc: serde_json::Value = serde_json::from_slice(&std::fs::read(path)?)?;
                if previous
                    .setting_keys
                    .iter()
                    .try_fold(&doc, |node, key| node.get(key))
                    .is_none()
                {
                    continue;
                }
            }
            consider(key);
        }
        // Users upgrading from the embedded bundle may have no per-item receipt.
        if let Some(cli) = self.target_cli
            && base.commit != latest.commit
        {
            for row in fs::scanner::scan_special(
                &self.source_dir,
                &self.dest_dir,
                cli,
                &mut GitCacheReadLocks::new()?,
            )? {
                if !row.dest_path.is_file() {
                    continue;
                }
                if row.is_settings_file() {
                    for entry in fs::installer::scan_setting_entries(&row)? {
                        if entry
                            .setting_entry
                            .as_ref()
                            .is_some_and(|s| s.current.is_some())
                        {
                            consider(&entry.display_name());
                        }
                    }
                } else {
                    consider(&row.display_name());
                }
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{app::test_support::fresh_app, target::TargetCli};

    #[test]
    fn removed_settings_and_instructions_are_reported_only_while_installed() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let mut app = fresh_app();
        app.target_cli = Some(TargetCli::Claude);
        app.source_dir = fixture.path().join("base");
        app.dest_dir = fixture.path().join(".claude");
        std::fs::create_dir(&app.dest_dir)?;
        std::fs::create_dir(&app.source_dir)?;
        std::fs::write(
            app.source_dir.join("settings.json"),
            r#"{"removed": true, "neverInstalled": true}"#,
        )?;
        std::fs::write(
            app.dest_dir.join("settings.json"),
            r#"{"removed": false, "private": 7}"#,
        )?;
        for root in [&app.source_dir, &app.dest_dir] {
            std::fs::write(root.join("CLAUDE.md"), "instructions")?;
        }
        let catalog = |id: &str| {
            serde_json::from_value::<Catalog>(serde_json::json!({
                "schema": 1, "generation": 2, "commit": id, "minimum_installer": "2.5.0",
                "content_sha256": "", "items": {}, "registrations": {}
            }))
        };
        let (before, after) = (catalog("base")?, catalog("latest")?);
        assert_eq!(
            app.retired_files(&before, &after, &Receipts::new())?,
            BTreeSet::from([
                "config/settings.json/removed".into(),
                "config/CLAUDE.md".into()
            ])
        );
        assert_eq!(
            std::fs::read_to_string(app.dest_dir.join("CLAUDE.md"))?,
            "instructions"
        );
        Ok(())
    }
}
