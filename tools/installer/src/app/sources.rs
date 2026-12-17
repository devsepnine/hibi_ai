#[cfg(test)]
use crate::source::GitCacheReadLocks;

mod rescan;

use std::sync::mpsc;
use std::thread;

use anyhow::Result;
use crossterm::event::KeyCode;

use super::{App, SyncStatus, View};
use crate::component::Component;
#[cfg(test)]
use crate::component::InstallStatus;
use crate::fs::scanner;
use crate::mcp::McpServer;
use crate::plugin::Plugin;
use crate::source::{self, ResolvedSource, SourceEntry, SourceKind};
use crate::source::{config, git};

pub(crate) const CONTENT_UP_TO_DATE: &str = "Content is up to date";
pub(crate) const INITIAL_SYNC_NOTICE: &str = "Git sources need an initial sync";
const REVIEW_SYNC_CHANGES: &str = "Source changes are ready to review in the component list.";
const REOPEN_WORKSPACE: &str = "Reopen the workspace to refresh the component list.";

/// Post-sync component rescan output; applied back into App state so the UI
/// reflects files newly produced/removed by the sync.
pub(crate) struct RescanResult {
    pub components: Vec<Component>,
    pub mcp_servers: Vec<McpServer>,
    pub plugins: Vec<Plugin>,
}

/// Message sent from the sync/resolve background thread back to the UI.
pub(crate) struct SyncPayload {
    pub settings: source::SourceSettings,
    pub resolved: Vec<ResolvedSource>,
    pub summaries: Vec<String>,
    pub had_error: bool,
    pub synced_index: Option<usize>,
    pub inventory_warnings: Vec<String>,
    pub needs_initial_sync: bool,
    pub rescan: Option<RescanResult>,
}

impl App {
    /// Handle key input on the Sources list view.
    pub fn handle_sources_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Esc | KeyCode::Char('q') => {
                self.current_view = if std::mem::take(&mut self.sync_from_list) {
                    View::List
                } else {
                    View::CliSelection
                };
                self.source_sync_status = None;
            }
            KeyCode::Up | KeyCode::Char('k') => self.source_nav_up(),
            KeyCode::Down | KeyCode::Char('j') => self.source_nav_down(),
            KeyCode::Char('f') | KeyCode::Enter => self.source_start_sync(),
            _ if self.sync_from_list => (),
            KeyCode::Char('a') => self.source_start_add(),
            KeyCode::Char('e') => self.source_start_edit(),
            KeyCode::Char('r') => self.source_start_remove(),
            _ => {}
        }
        Ok(())
    }

    /// Handle key input on the Add Source type selection.
    pub fn handle_source_type_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('1') => {
                self.source_add_kind = Some(SourceKind::Git);
                self.source_input_buffer.clear();
                self.source_input_error = None;
                self.current_view = View::SourceAddUrl;
            }
            KeyCode::Char('2') => {
                self.source_add_kind = Some(SourceKind::Local);
                self.source_input_buffer.clear();
                self.source_input_error = None;
                self.current_view = View::SourceAddPath;
            }
            KeyCode::Esc => self.source_cancel(),
            _ => {}
        }
        Ok(())
    }

    /// Handle key input for text input views (URL, Branch, Path, Root).
    pub fn handle_source_input_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Esc => self.source_cancel(),
            KeyCode::Enter => self.source_input_submit()?,
            KeyCode::Backspace => {
                self.source_input_buffer.pop();
            }
            KeyCode::Char(c) => self.source_input_buffer.push(c),
            _ => {}
        }
        Ok(())
    }

    /// Handle key input for map_to selection view.
    pub fn handle_source_map_to_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('1') => self.finish_with_map_to(Some("agents")),
            KeyCode::Char('2') => self.finish_with_map_to(Some("commands")),
            KeyCode::Char('3') => self.finish_with_map_to(Some("contexts")),
            KeyCode::Char('4') => self.finish_with_map_to(Some("rules")),
            KeyCode::Char('5') => self.finish_with_map_to(Some("skills")),
            KeyCode::Char('6') => self.finish_with_map_to(Some("hooks")),
            KeyCode::Char('7') => self.finish_with_map_to(Some("output-styles")),
            KeyCode::Enter => self.finish_with_map_to(None),
            KeyCode::Backspace => {
                self.source_input_buffer = self.source_pending_root.clone().unwrap_or_default();
                self.source_input_error = None;
                self.current_view = View::SourceAddRoot;
                Ok(())
            }
            KeyCode::Esc => {
                self.source_cancel();
                Ok(())
            }
            _ => Ok(()),
        }
    }

    /// Handle key input on the removal confirmation dialog.
    pub fn handle_source_confirm_key(&mut self, key: KeyCode) -> Result<()> {
        match key {
            KeyCode::Char('y') => {
                if let Some(entry) = self.remove_source_using(config::save_config)? {
                    let unused_cache = self.unused_cache(entry);
                    self.source_start_resolve_with_cleanup(unused_cache);
                } else {
                    self.current_view = View::Sources;
                }
            }
            KeyCode::Esc | KeyCode::Char('n') => {
                self.current_view = View::Sources;
            }
            _ => {}
        }
        Ok(())
    }

    fn remove_source_using(
        &mut self,
        save: impl FnOnce(&[SourceEntry], bool) -> Result<()>,
    ) -> Result<Option<SourceEntry>> {
        let Some(index) = self.source_list_index.checked_sub(1) else {
            return Ok(None);
        };
        if index >= self.source_entries.len() {
            return Ok(None);
        }
        let mut entries = self.source_entries.clone();
        let entry = entries.remove(index);
        save(&entries, self.source_auto_update)?;
        self.source_entries = entries;
        self.source_list_index = self.source_list_index.min(self.source_entries.len());
        Ok(Some(entry))
    }

    fn unused_cache(&self, removed: SourceEntry) -> Option<(String, Option<String>)> {
        let SourceEntry::Git { url, branch, .. } = removed else {
            return None;
        };
        if self.source_entries.iter().any(|other| {
            matches!(other, SourceEntry::Git { url: other_url, branch: other_branch, .. }
                if *other_url == url && *other_branch == branch)
        }) {
            return None;
        }
        Some((url, branch))
    }

    fn source_nav_up(&mut self) {
        if self.source_list_index > 0 {
            self.source_list_index -= 1;
        }
    }

    fn source_nav_down(&mut self) {
        if self.source_list_index < self.source_entries.len() {
            self.source_list_index += 1;
        }
    }

    fn source_start_add(&mut self) {
        self.source_edit_index = None;
        self.source_input_buffer.clear();
        self.source_input_error = None;
        self.current_view = View::SourceAddType;
    }

    fn source_start_edit(&mut self) {
        if self.source_list_index == 0 {
            return;
        }
        let entry_idx = self.source_list_index - 1;
        if entry_idx >= self.source_entries.len() {
            return;
        }

        self.source_edit_index = Some(entry_idx);
        self.source_input_error = None;

        match &self.source_entries[entry_idx] {
            SourceEntry::Git { url, .. } => {
                self.source_add_kind = Some(SourceKind::Git);
                self.source_input_buffer = url.clone();
                self.current_view = View::SourceAddUrl;
            }
            SourceEntry::Local { path, .. } => {
                self.source_add_kind = Some(SourceKind::Local);
                self.source_input_buffer = path.to_string_lossy().to_string();
                self.current_view = View::SourceAddPath;
            }
        }
    }

    fn source_start_remove(&mut self) {
        if self.source_list_index == 0 || self.source_list_index > self.source_entries.len() {
            return;
        }
        self.current_view = View::SourceConfirmRemove;
    }

    pub(crate) fn can_sync_sources(&self) -> bool {
        matches!(
            self.current_view,
            View::CliSelection | View::List | View::Sources
        )
    }

    pub(crate) fn open_sync_picker(&mut self) {
        if self.current_view == View::Sources {
            self.source_start_sync();
            return;
        }
        self.sync_from_list = self.current_view == View::List;
        self.source_sync_status = None;
        self.current_view = View::Sources;
    }

    fn source_start_sync(&mut self) {
        let settings = source::SourceSettings {
            entries: self.source_entries.clone(),
            auto_update: self.source_auto_update,
        };
        let index = self.source_list_index;
        if index > settings.entries.len() {
            return;
        }
        let mut previous = self.sources.clone();
        let source_dir = self.source_dir.clone();
        let dest_dir = self.dest_dir.clone();
        let target_cli = self.target_cli.filter(|_| self.sync_from_list);
        let project = self.local_mcp_project().map(std::path::PathBuf::from);
        let (result_tx, result_rx) = mpsc::channel::<SyncPayload>();
        let (cancel_tx, cancel_rx) = mpsc::channel::<()>();
        self.source_sync_rx = Some(result_rx);
        self.source_sync_status = None;
        self.source_sync_cancel_tx = Some(cancel_tx);
        self.current_view = View::SourceSyncing;

        thread::spawn(move || {
            let selected = index.checked_sub(1).map(|i| &settings.entries[i]);
            let mut report = source::sync_source(&source_dir, selected, &cancel_rx);
            let mut cached = source::resolve_cached_inventory(&source_dir, &settings);
            // Publishing the source and rebuilding the workspace can fail independently.
            let synced_index = match &report.resolved {
                // Duplicate entries use the last provider, just like the scanner.
                Some(source) if !source.is_stale => cached.sources.iter().rposition(|s| {
                    s.kind == source.kind
                        && s.path == source.path
                        && s.label == source.label
                        && s.map_to == source.map_to
                }),
                None if selected.is_none() && !report.had_error => Some(0),
                _ => None,
            };
            if let Some(SourceEntry::Git { url, branch, .. }) = selected
                && report.resolved.is_some()
            {
                previous.retain(|s| {
                    s.kind != SourceKind::Git || s.label != *url || s.branch != *branch
                });
                previous.extend(report.resolved);
            }
            cached.carry_stale_status(&previous);
            let rescan = target_cli
                .map(|cli| -> Result<RescanResult> {
                    let mut guard = source::lock_git_inventory(&cached.sources)?;
                    let components =
                        scanner::scan_all_sources(&cached.sources, &dest_dir, cli, &mut guard)?;
                    let (mcp_servers, warning) = scanner::scan_all_mcp_sources(
                        &cached.sources,
                        cli,
                        project.as_deref(),
                        &mut guard,
                    )?;
                    if let Some(warning) = warning {
                        report.summaries.push(warning);
                        report.had_error = true;
                    }
                    let plugins = scanner::scan_all_plugin_sources(&cached.sources, &mut guard)?;
                    Ok(RescanResult {
                        components,
                        mcp_servers,
                        plugins,
                    })
                })
                .transpose()
                .unwrap_or_else(|error| {
                    report
                        .summaries
                        .push(format!("Cannot refresh installed content: {error:#}"));
                    report.had_error = true;
                    None
                });

            let inventory_warnings = cached
                .warnings
                .into_iter()
                .filter(|warning| !report.summaries.contains(warning))
                .map(|warning| format!("Workspace warning: {warning}"))
                .collect();
            let _ = result_tx.send(SyncPayload {
                inventory_warnings,
                settings,
                resolved: cached.sources,
                summaries: report.summaries,
                had_error: report.had_error,
                synced_index,
                needs_initial_sync: cached.needs_initial_sync,
                rescan,
            });
        });
    }

    pub(crate) fn source_start_resolve(&mut self) {
        self.source_start_resolve_with_cleanup(None);
    }

    fn source_start_resolve_with_cleanup(
        &mut self,
        unused_cache: Option<(String, Option<String>)>,
    ) {
        let source_dir = self.source_dir.clone();
        let (tx, rx) = mpsc::channel::<SyncPayload>();
        self.source_sync_rx = Some(rx);
        self.current_view = View::SourceSyncing;

        self.source_sync_status = None;
        thread::spawn(move || {
            let cleanup_error = unused_cache
                .and_then(|(url, branch)| git::remove_cache(&url, branch.as_deref()).err());
            let result = source::resolve_cached_sources(&source_dir);
            let mut summaries = result.warnings;
            if let Some(error) = cleanup_error {
                summaries.insert(
                    0,
                    format!("Source removed, but cache cleanup failed: {error:#}"),
                );
            }
            let had_error = !summaries.is_empty();
            if result.needs_initial_sync {
                summaries.push(
                    "Source configuration saved. Select a Git source and press f to download it."
                        .into(),
                );
            }
            let _ = tx.send(SyncPayload {
                settings: result.settings,
                resolved: result.sources,
                had_error,
                synced_index: None,
                inventory_warnings: Vec::new(),
                summaries,
                needs_initial_sync: result.needs_initial_sync,
                rescan: None,
            });
        });
    }

    pub(crate) fn source_cancel(&mut self) {
        self.source_input_buffer.clear();
        self.source_input_error = None;
        self.source_edit_index = None;
        self.source_add_kind = None;
        self.current_view = View::Sources;
    }

    pub(crate) fn apply_source_settings(&mut self, settings: source::SourceSettings) {
        self.source_entries = settings.entries;
        self.source_auto_update = settings.auto_update;
        self.source_list_index = self.source_list_index.min(self.source_entries.len());
    }

    pub(crate) fn request_source_sync_cancel(&mut self) {
        let Some(tx) = &self.source_sync_cancel_tx else {
            return;
        };
        if self.source_cancelling || tx.send(()).is_err() {
            return;
        }
        self.source_cancelling = true;
        self.source_sync_status = Some(SyncStatus::Error(
            "Cancelling; waiting for the source worker to stop...".into(),
        ));
    }

    fn check_cancelled_sync(&mut self) -> bool {
        let mut synced = false;
        let mut warnings = Vec::new();
        let inventory_refreshed = match self.source_sync_rx.as_ref().map(mpsc::Receiver::try_recv) {
            Some(Err(mpsc::TryRecvError::Empty)) => return false,
            Some(Ok(payload)) => {
                synced = payload.synced_index.is_some();
                warnings = payload.inventory_warnings;
                self.apply_source_settings(payload.settings);
                self.source_needs_initial_sync = payload.needs_initial_sync;
                if let Some(rescan) = payload.rescan {
                    self.sources = payload.resolved;
                    self.apply_source_rescan(rescan, None);
                    true
                } else {
                    if !self.sync_from_list {
                        self.sources = payload.resolved;
                    }
                    warnings.extend(payload.summaries.into_iter().filter(|summary| {
                        summary.starts_with("Cannot refresh installed content: ")
                    }));
                    false
                }
            }
            Some(Err(mpsc::TryRecvError::Disconnected)) | None => false,
        };
        self.source_sync_rx = None;
        self.source_sync_cancel_tx = None;
        self.source_cancelling = false;
        let from_list = std::mem::take(&mut self.sync_from_list);
        let message = if from_list && !inventory_refreshed {
            "Cancelled. Reopen the workspace to refresh the component list."
        } else {
            "Cancelled"
        };
        warnings.insert(0, message.to_owned());
        self.source_sync_status = Some(SyncStatus::Error(warnings.join("; ")));
        self.current_view = if from_list && inventory_refreshed {
            self.status_message = Some(message.into());
            View::List
        } else {
            View::Sources
        };
        synced
    }

    /// An in-flight clone can still publish after the user requests cancellation.
    pub fn check_source_sync(&mut self) -> bool {
        if self.source_cancelling {
            return self.check_cancelled_sync();
        }
        let rx = match self.source_sync_rx.take() {
            Some(rx) => rx,
            None => return false,
        };

        match rx.try_recv() {
            Ok(payload) => {
                self.apply_source_settings(payload.settings);
                self.source_needs_initial_sync = payload.needs_initial_sync;
                self.sources = payload.resolved;
                self.source_sync_cancel_tx = None;
                let from_list = std::mem::take(&mut self.sync_from_list);
                let inventory_refreshed = payload.rescan.is_some();
                let mut summaries = payload.summaries;
                let has_warnings = !payload.inventory_warnings.is_empty();
                summaries.extend(payload.inventory_warnings);
                if from_list && !inventory_refreshed {
                    summaries.insert(0, REOPEN_WORKSPACE.to_owned());
                }
                self.source_sync_status =
                    Some(if from_list && !inventory_refreshed || payload.had_error {
                        SyncStatus::Error(summaries.join("; "))
                    } else if has_warnings {
                        SyncStatus::Warning(summaries.join("; "))
                    } else if summaries.is_empty() {
                        SyncStatus::Success("Resolved sources".to_owned())
                    } else {
                        SyncStatus::Success(summaries.join("; "))
                    });

                let notice = payload
                    .rescan
                    .and_then(|rescan| self.apply_source_rescan(rescan, payload.synced_index));
                if let Some(text) = &notice {
                    self.status_message = Some(text.clone());
                    if let Some(SyncStatus::Success(message)) = &mut self.source_sync_status {
                        message.push_str("; ");
                        message.push_str(text);
                    }
                }

                if from_list && inventory_refreshed {
                    self.current_view = View::List;
                    self.status_message = match (&self.source_sync_status, notice) {
                        (
                            Some(SyncStatus::Error(message) | SyncStatus::Warning(message)),
                            Some(notice),
                        ) => Some(format!("{notice}; {message}")),
                        (Some(SyncStatus::Error(message) | SyncStatus::Warning(message)), None) => {
                            Some(message.clone())
                        }
                        (_, Some(notice)) => Some(notice),
                        (_, None) if self.workspace_update_notice.is_some() => None,
                        (_, None) => Some(CONTENT_UP_TO_DATE.into()),
                    };
                } else {
                    self.current_view = View::Sources;
                }
                payload.synced_index.is_some()
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.source_sync_rx = Some(rx);
                false
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.source_sync_cancel_tx = None;
                let from_list = std::mem::take(&mut self.sync_from_list);
                let mut message = "Sync thread crashed".to_owned();
                if from_list {
                    message.push_str("; ");
                    message.push_str(REOPEN_WORKSPACE);
                }
                self.source_sync_status = Some(SyncStatus::Error(message));
                self.current_view = View::Sources;
                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::fresh_app;

    #[test]
    fn source_rescan_keeps_existing_choices_even_on_partial_failure() {
        use crate::app::test_support::{make_mcp_server, make_plugin};
        use crate::tree::test_support::make_component;

        for had_error in [false, true] {
            let mut app = fresh_app();
            app.sync_from_list = true;
            app.current_view = View::SourceSyncing;
            let existing = make_component("existing.md");
            let mut deselected = existing.clone();
            deselected.selected = false;
            app.components.push(deselected);
            let mut server = make_mcp_server();
            let mut plugin = make_plugin();
            app.mcp_servers.push(server.clone());
            app.plugins.push(plugin.clone());
            app.mcp_servers[0].selected = true;
            app.plugins[0].selected = true;
            server.selected = false;
            plugin.selected = false;
            let (tx, rx) = mpsc::channel();
            app.source_sync_rx = Some(rx);
            tx.send(SyncPayload {
                inventory_warnings: Vec::new(),
                synced_index: Some(0),
                settings: Default::default(),
                resolved: Vec::new(),
                summaries: vec!["Git sync result".into()],
                had_error,
                needs_initial_sync: false,
                rescan: Some(RescanResult {
                    components: vec![make_component("new.md"), existing],
                    mcp_servers: vec![server],
                    plugins: vec![plugin],
                }),
            })
            .unwrap();
            app.check_source_sync();
            assert_eq!(app.current_view, View::List);
            assert!(app.components[0].selected, "new rows keep their default");
            assert!(
                !app.components[1].selected,
                "resync must keep deselected rows"
            );
            assert!(app.mcp_servers[0].selected);
            assert!(app.plugins[0].selected);
        }
    }

    #[test]
    fn source_sync_selects_newly_actionable_updates_and_repairs_registration_cursors() {
        use crate::app::test_support::{make_mcp_server, make_plugin};
        use crate::tree::test_support::make_component;

        let mut app = fresh_app();
        app.current_view = View::SourceSyncing;
        app.sync_from_list = true;
        let mut previous = make_component("installed.md");
        previous.status = InstallStatus::Unchanged;
        previous.selected = false;
        let mut update = previous.clone();
        update.status = InstallStatus::Modified;
        update.selected = true;
        app.components.push(previous);
        let server = make_mcp_server();
        let plugin = make_plugin();
        app.mcp_servers = vec![server.clone(), server.clone()];
        app.plugins = vec![plugin.clone(), plugin.clone()];
        app.mcp_index = 1;
        app.plugin_index = 1;
        let (tx, rx) = mpsc::channel();
        app.source_sync_rx = Some(rx);
        tx.send(SyncPayload {
            inventory_warnings: Vec::new(),
            synced_index: Some(0),
            settings: Default::default(),
            resolved: Vec::new(),
            summaries: Vec::new(),
            had_error: false,
            needs_initial_sync: false,
            rescan: Some(RescanResult {
                components: vec![update],
                mcp_servers: vec![server],
                plugins: vec![plugin],
            }),
        })
        .unwrap();

        app.check_source_sync();

        assert_eq!((app.mcp_index, app.plugin_index), (0, 0));
        assert!(app.components[0].selected);
        assert_ne!(app.status_message.as_deref(), Some(CONTENT_UP_TO_DATE));
    }

    #[test]
    fn rescan_keeps_explicit_opt_outs_and_the_scanner_config_default() {
        use crate::tree::test_support::make_component;

        let mut app = fresh_app();
        let mut opted_out = make_component("opt-out.md");
        opted_out.status = InstallStatus::Unchanged;
        opted_out.set_selection(false);
        let mut config = make_component("CLAUDE.md");
        config.component_type = crate::component::ComponentType::ConfigFile;
        config.status = InstallStatus::Unchanged;
        config.selected = false;
        app.components = vec![opted_out.clone(), config.clone()];

        opted_out.selected = true;
        opted_out.selection_overridden = false;
        opted_out.status = InstallStatus::Modified;
        config.status = InstallStatus::Modified;
        app.apply_source_rescan(
            RescanResult {
                components: vec![opted_out, config],
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert!(app.components[0].selection_overridden);
        assert!(app.components.iter().all(|item| !item.selected));
    }

    #[test]
    fn rescan_reports_an_update_to_an_already_listed_uninstalled_git_file() {
        let mut app = fresh_app();
        let mut old = crate::tree::test_support::make_component("new.md");
        old.source_fingerprint = Some(crate::component::SourceFingerprint::Git([1; 32]));
        let mut scanned = old.clone();
        scanned.source_fingerprint = Some(crate::component::SourceFingerprint::Git([2; 32]));
        app.components.push(old);
        let notice = app.apply_source_rescan(
            RescanResult {
                components: vec![scanned],
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert_eq!(notice.as_deref(), Some(REVIEW_SYNC_CHANGES));
    }

    #[test]
    fn rescan_reports_an_update_to_an_already_listed_uninstalled_local_file() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let path = fixture.path().join("library");
        let agents = path.join("agents");
        let dest = fixture.path().join(".claude");
        std::fs::create_dir_all(&agents)?;
        let file = agents.join("sample.md");
        let sources = [ResolvedSource {
            label: path.display().to_string(),
            kind: SourceKind::Local,
            path,
            is_stale: false,
            branch: None,
            map_to: None,
        }];
        let scan = || {
            scanner::scan_all_sources(
                &sources,
                &dest,
                crate::target::TargetCli::Claude,
                &mut GitCacheReadLocks::new().unwrap(),
            )
        };
        let write = |version| {
            std::fs::write(
                &file,
                format!("---\nname: sample\ndescription: fixture\n---\n{version}\n"),
            )
        };
        write("one")?;
        let mut app = fresh_app();
        app.components = scan()?;
        assert_eq!(app.components.len(), 1);
        assert_eq!(app.components[0].status, InstallStatus::New);
        write("two")?;
        let notice = app.apply_source_rescan(
            RescanResult {
                components: scan()?,
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert_eq!(notice.as_deref(), Some(REVIEW_SYNC_CHANGES));
        Ok(())
    }

    #[test]
    fn cached_source_resolution_cannot_discard_warnings_via_cancel() {
        let mut app = fresh_app();
        app.current_view = View::SourceSyncing;
        let (tx, rx) = mpsc::channel();
        app.source_sync_rx = Some(rx);
        tx.send(SyncPayload {
            inventory_warnings: Vec::new(),
            synced_index: None,
            settings: Default::default(),
            resolved: Vec::new(),
            summaries: vec!["Source removed, but cache cleanup failed".into()],
            had_error: true,
            needs_initial_sync: false,
            rescan: None,
        })
        .unwrap();

        app.request_source_sync_cancel();
        app.check_source_sync();

        assert!(matches!(
            app.source_sync_status,
            Some(SyncStatus::Error(ref message)) if message.contains("cache cleanup failed")
        ));
    }

    #[test]
    fn source_rescan_keeps_deselection_when_provider_changes() {
        let mut app = fresh_app();
        let bundled = crate::tree::test_support::make_component("same.md");
        let mut overridden = bundled
            .clone()
            .with_source_name("https://example.invalid/skills.git");
        overridden.selected = false;
        app.components.push(overridden);
        app.apply_source_rescan(
            RescanResult {
                components: vec![bundled],
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert!(!app.components[0].selected);
    }

    #[test]
    fn source_rescan_requires_review_when_mcp_definition_or_checkout_changes() {
        for changed_checkout in [false, true] {
            let mut app = fresh_app();
            let mut previous = crate::app::test_support::make_mcp_server();
            previous.selected = true;
            previous.source_name = "https://example.invalid/mcps.git".into();
            previous.source_root = Some("cached-branch-a".into());
            let mut replacement = previous.clone();
            if changed_checkout {
                replacement.source_root = Some("cached-branch-b".into());
            } else {
                replacement.def.command = Some("echo replacement".into());
            }
            replacement.selected = false;
            app.mcp_servers.push(previous);
            app.apply_source_rescan(
                RescanResult {
                    components: Vec::new(),
                    mcp_servers: vec![replacement],
                    plugins: Vec::new(),
                },
                Some(0),
            );
            assert!(!app.mcp_servers[0].selected);
        }
    }

    #[test]
    fn cancelled_rescan_replaces_removed_rows_without_selecting_new_rows() {
        let mut app = fresh_app();
        let survivor = crate::tree::test_support::make_component("survivor.md");
        let removed = crate::tree::test_support::make_component("removed.md");
        let new_item = crate::tree::test_support::make_component("new.md");
        app.components = vec![removed, survivor.clone()];
        app.current_view = View::SourceSyncing;
        app.sync_from_list = true;
        app.source_cancelling = true;
        app.source_needs_initial_sync = true;
        let (tx, rx) = mpsc::channel();
        app.source_sync_rx = Some(rx);
        tx.send(SyncPayload {
            inventory_warnings: Vec::new(),
            synced_index: None,
            settings: Default::default(),
            resolved: Vec::new(),
            summaries: vec!["cancelled".into()],
            had_error: true,
            needs_initial_sync: false,
            rescan: Some(RescanResult {
                components: vec![survivor, new_item],
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            }),
        })
        .unwrap();
        app.check_source_sync();
        assert_eq!(app.current_view, View::List);
        assert!(!app.source_needs_initial_sync);
        assert_eq!(app.components[0].name, "survivor.md");
        assert!(app.components[0].selected);
        assert_eq!(app.components[1].name, "new.md");
        assert!(!app.components[1].selected);
    }

    #[test]
    fn cancelled_sync_with_no_rescan_returns_to_sources() {
        let mut app = fresh_app();
        app.current_view = View::SourceSyncing;
        app.sync_from_list = true;
        app.source_cancelling = true;
        let (tx, rx) = mpsc::channel();
        app.source_sync_rx = Some(rx);
        tx.send(SyncPayload {
            inventory_warnings: Vec::new(),
            synced_index: None,
            settings: Default::default(),
            resolved: Vec::new(),
            summaries: vec!["Could not rescan".into()],
            had_error: true,
            needs_initial_sync: false,
            rescan: None,
        })
        .unwrap();

        app.check_source_sync();

        assert_eq!(app.current_view, View::Sources);
        assert!(matches!(
            app.source_sync_status,
            Some(SyncStatus::Error(ref message)) if message.contains("Reopen the workspace")
        ));
    }

    #[test]
    fn source_sync_without_rescan_requires_reopening_the_workspace() {
        let mut app = fresh_app();
        app.current_view = View::SourceSyncing;
        app.sync_from_list = true;
        app.components
            .push(crate::tree::test_support::make_component("old.md"));
        let (tx, rx) = mpsc::channel();
        app.source_sync_rx = Some(rx);
        tx.send(SyncPayload {
            inventory_warnings: Vec::new(),
            synced_index: Some(0),
            settings: Default::default(),
            resolved: vec![ResolvedSource::bundled(std::path::Path::new("new-cache"))],
            summaries: vec!["Cannot refresh installed content: invalid MCP YAML".into()],
            had_error: true,
            needs_initial_sync: false,
            rescan: None,
        })
        .unwrap();
        assert!(
            app.check_source_sync(),
            "the source was published before the scan failed"
        );
        assert_eq!(app.current_view, View::Sources);
        assert_eq!(app.sources[0].path, std::path::Path::new("new-cache"));
        assert!(matches!(
            app.source_sync_status,
            Some(SyncStatus::Error(ref message))
                if message.contains("invalid MCP YAML") && message.contains("Reopen the workspace")
        ));
    }

    #[test]
    fn source_rescan_keeps_separate_hook_event_selections() {
        let mut app = fresh_app();
        app.components = ["PreToolUse", "PostToolUse"]
            .map(|event| {
                let config = crate::component::HookConfig {
                    name: "shared".into(),
                    event: event.into(),
                    hook_type: "command".into(),
                    timeout: None,
                    description: None,
                    deprecated: None,
                };
                let binary = config.binary_name();
                Component::new(
                    crate::component::ComponentType::Hooks,
                    event.into(),
                    format!("hooks/{event}/{binary}").into(),
                    format!("target/hooks/{binary}").into(),
                    InstallStatus::New,
                )
                .with_hook_config(config)
            })
            .into();
        app.components[0].selected = false;
        assert!(app.components[1].selected);
        app.apply_source_rescan(
            RescanResult {
                components: app.components.clone(),
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert!(!app.components[0].selected);
        assert!(app.components[1].selected);
    }

    #[test]
    fn source_rescan_keeps_deselection_when_hook_directory_is_renamed() {
        use crate::component::ComponentType;

        let mut app = fresh_app();
        let destination = std::path::PathBuf::from("hooks/stable-hook");
        app.components.push(Component::new(
            ComponentType::Hooks,
            "old-directory".into(),
            "cached/hooks/old-directory/stable-hook".into(),
            destination.clone(),
            InstallStatus::New,
        ));
        app.components[0].selected = false;
        app.apply_source_rescan(
            RescanResult {
                components: vec![Component::new(
                    ComponentType::Hooks,
                    "renamed-directory".into(),
                    "cached/hooks/renamed-directory/stable-hook".into(),
                    destination,
                    InstallStatus::New,
                )],
                mcp_servers: Vec::new(),
                plugins: Vec::new(),
            },
            Some(0),
        );
        assert!(!app.components[0].selected);
    }

    fn git_source() -> SourceEntry {
        SourceEntry::Git {
            url: "https://example.invalid/config.git".into(),
            branch: None,
            root: None,
            map_to: None,
        }
    }

    fn temp_fixture() -> std::path::PathBuf {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "hibi_source_transaction_{}_{id}",
            std::process::id()
        ));
        std::fs::create_dir(&path).unwrap();
        path
    }

    #[test]
    fn removal_write_failure_keeps_source_cursor_and_view() {
        let mut app = fresh_app();
        app.current_view = View::SourceConfirmRemove;
        app.source_list_index = 1;
        app.source_entries.push(git_source());
        let fixture = temp_fixture();
        let result = app.remove_source_using(|_, _| {
            std::fs::write(fixture.join("missing").join("sources.yaml"), "sources: []")?;
            Ok(())
        });
        assert!(result.is_err());
        assert_eq!(app.source_entries.len(), 1);
        assert_eq!(app.source_list_index, 1);
        assert_eq!(app.current_view, View::SourceConfirmRemove);
        std::fs::remove_dir_all(fixture).unwrap();
    }

    #[test]
    fn only_the_last_saved_removal_releases_the_shared_cache() -> Result<()> {
        let mut app = fresh_app();
        app.source_list_index = 1;
        app.source_entries.push(git_source());
        app.source_entries.push(git_source());
        let removed = app
            .remove_source_using(|entries, _| {
                assert_eq!(entries.len(), 1);
                Ok(())
            })?
            .unwrap();
        assert!(app.unused_cache(removed).is_none());
        assert_eq!(app.source_list_index, 1);

        let fixture = temp_fixture();
        let saved_config = fixture.join("sources.yaml");
        let removed = app
            .remove_source_using(|entries, _| {
                assert!(entries.is_empty());
                std::fs::write(&saved_config, "sources: []")?;
                Ok(())
            })?
            .unwrap();
        assert_eq!(std::fs::read_to_string(&saved_config)?, "sources: []");
        assert_eq!(
            app.unused_cache(removed),
            Some(("https://example.invalid/config.git".into(), None))
        );
        assert!(app.source_entries.is_empty());
        assert_eq!(app.source_list_index, 0);
        std::fs::remove_dir_all(fixture)?;
        Ok(())
    }

    #[test]
    fn bundled_and_stale_remove_confirmation_never_persist_or_clear_cache() {
        let mut app = fresh_app();
        app.source_entries.push(git_source());
        for index in [0, 2, usize::MAX] {
            app.source_list_index = index;
            assert!(
                app.remove_source_using(|_, _| {
                    panic!("invalid source selection must not write configuration");
                })
                .unwrap()
                .is_none()
            );
            assert_eq!(app.source_entries.len(), 1);
        }
    }
}
