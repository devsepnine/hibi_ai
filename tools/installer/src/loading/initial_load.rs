use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::thread;
use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, poll};

use crate::app::{App, TargetCli, View};
use crate::fs;

use super::scan::RefreshResult;

/// Start a background thread to scan all sources for initial loading.
pub(crate) fn start_loading_thread(app: &App, refresh_tx: &Sender<Result<RefreshResult>>) {
    let tx_clone = refresh_tx.clone();
    let source_dir = app.source_dir.clone();
    let sources = app.sources.clone();
    let settings = crate::source::SourceSettings {
        entries: app.source_entries.clone(),
        auto_update: app.source_auto_update,
    };
    let dest_dir = app.dest_dir.clone();
    let target_cli = app.target_cli.unwrap_or(TargetCli::Claude);
    let project = app.local_mcp_project().map(std::path::PathBuf::from);

    thread::spawn(move || {
        let result = super::worker_result(|| {
            let mut resolved = crate::source::resolve_cached_inventory(&source_dir, &settings);
            let mut guard = crate::source::lock_git_inventory(&resolved.sources)?;
            resolved.carry_stale_status(&sources);
            let mut cleaned = Vec::new();
            // Catalog removals stay visible for explicit review. Scanning a
            // stale embedded source must never delete a newer installed file.
            guard.protect_path(&source_dir.join(crate::source::catalog::BASE))?;
            if !source_dir.join(crate::source::catalog::BASE).is_file() {
                let _manifest = fs::manifest::lock_manifest(&fs::manifest::manifest_path()?)?;
                let record = fs::manifest::recorded_install(&dest_dir);
                cleaned.extend(fs::installer::auto_cleanup_deprecated_hooks(
                    &source_dir,
                    &dest_dir,
                    &mut guard,
                )?);
                cleaned.extend(fs::installer::auto_cleanup_renamed_skills(
                    &source_dir,
                    &dest_dir,
                    &record.ids,
                    &mut guard,
                )?);
                let unshipped = fs::installer::auto_cleanup_unshipped_files(
                    &source_dir,
                    &dest_dir,
                    &record,
                    &mut guard,
                )?;
                cleaned.extend(unshipped.report);
                if !unshipped.settled.is_empty() {
                    // A failure here only means the same IDs are judged again on the
                    // next launch, where a file already removed counts as gone.
                    let _ = fs::manifest::forget(&dest_dir, &unshipped.settled);
                }
            }
            let components =
                fs::scanner::scan_all_sources(&resolved.sources, &dest_dir, target_cli, &mut guard);
            let mcp_result = fs::scanner::scan_all_mcp_sources(
                &resolved.sources,
                target_cli,
                project.as_deref(),
                &mut guard,
            );
            let plugins = fs::scanner::scan_all_plugin_sources(&resolved.sources, &mut guard);

            match (components, mcp_result, plugins) {
                (Ok(c), Ok((m, mcp_warning)), Ok(p)) => Ok(RefreshResult::InitialLoad {
                    resolved,
                    components: c,
                    mcp_servers: m,
                    mcp_warning,
                    plugins: p,
                    cleaned_items: cleaned,
                }),
                (Err(e), _, _) | (_, Err(e), _) | (_, _, Err(e)) => Err(e),
            }
        });
        let _ = tx_clone.send(result);
    });
}

/// Handle a single tick of the Loading view.
pub(crate) fn handle_loading_view(
    app: &mut App,
    refresh_rx: &Receiver<Result<RefreshResult>>,
) -> Result<()> {
    if poll(Duration::from_millis(100))? {
        if let Event::Key(key) = event::read()? {
            if key.kind != KeyEventKind::Release && key.code == KeyCode::Char('q') {
                app.should_quit = true;
            }
        }
    }

    tick_loading(app, refresh_rx);
    Ok(())
}

pub(crate) fn tick_loading(app: &mut App, refresh_rx: &Receiver<Result<RefreshResult>>) {
    app.tick();

    match refresh_rx.try_recv() {
        Ok(Ok(RefreshResult::InitialLoad {
            resolved,
            components,
            mcp_servers,
            mcp_warning,
            plugins,
            cleaned_items,
        })) => {
            app.sources = resolved.sources;
            app.source_needs_initial_sync = resolved.needs_initial_sync;
            app.finish_loading(components, mcp_servers, plugins, cleaned_items);
            let mut warnings = resolved.warnings;
            warnings.extend(mcp_warning);
            if !warnings.is_empty() {
                let warning = warnings.join("; ");
                app.status_message = Some(match app.status_message.take() {
                    Some(message) => format!("{message}; {warning}"),
                    None => warning,
                });
            }
        }
        Ok(Ok(RefreshResult::Mcp(mut servers, warning))) if app.refreshing => {
            for server in &mut servers {
                server.selected = app
                    .mcp_servers
                    .iter()
                    .any(|previous| previous.def.name == server.def.name && previous.selected);
            }
            app.mcp_servers = servers;
            app.reset_visible_list_cursors();
            app.refreshing = false;
            app.current_view = View::List;
            if let Some(warning) = warning {
                app.status_message = Some(warning);
            }
            app.refresh_pending_notice();
        }
        Ok(Ok(_unexpected)) => {
            app.status_message = Some("Unexpected refresh payload during load".to_string());
            app.refreshing = false;
            app.current_view = View::CliSelection;
        }
        Ok(Err(e)) => {
            app.status_message = Some(format!("Error loading: {e:#}"));
            app.refreshing = false;
            app.current_view = View::CliSelection;
        }
        Err(TryRecvError::Empty) => {}
        Err(TryRecvError::Disconnected) => {
            app.status_message = Some("Loading failed".to_string());
            app.refreshing = false;
            app.current_view = View::CliSelection;
        }
    }
}
