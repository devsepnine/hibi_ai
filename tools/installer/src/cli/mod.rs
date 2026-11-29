use std::time::Duration;

use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::layout::Rect;

use crate::app::{self, App};
use crate::fs;
use crate::loading::{self, RefreshResult};
use crate::source;

/// Read a single key press, filtering out release events.
///
/// Modifier flags are not surfaced to callers: the focus-aware key model
/// distinguishes `KeyCode::Tab` from `KeyCode::BackTab` directly, so no
/// handler currently needs `Shift`/`Ctrl`/`Alt` state.
pub(crate) fn read_key_press() -> Result<Option<KeyCode>> {
    if let Event::Key(key) = event::read()? {
        if key.kind != KeyEventKind::Release {
            return Ok(Some(key.code));
        }
    }
    Ok(None)
}

pub(crate) fn dispatch_terminal_key(
    app: &mut App,
    code: KeyCode,
    area: Rect,
    refresh_tx: &std::sync::mpsc::Sender<Result<RefreshResult>>,
) -> Result<()> {
    match (app.current_view, code) {
        (app::View::List, KeyCode::Char('/')) => app.current_view = app::View::Search,
        (app::View::List, KeyCode::Esc) if !app.search_query.is_empty() => {
            app.set_search_query(String::new());
        }
        (app::View::Search, KeyCode::Char(c)) => {
            let mut query = app.search_query.clone();
            query.push(c);
            app.set_search_query(query);
        }
        (app::View::Search, KeyCode::Backspace) => {
            let mut query = app.search_query.clone();
            query.pop();
            app.set_search_query(query);
        }
        (app::View::Search, KeyCode::Enter | KeyCode::Esc) => {
            if code == KeyCode::Esc {
                app.set_search_query(String::new());
            }
            app.focus_content();
            app.current_view = app::View::List;
        }
        (app::View::Search, _) => {}
        (app::View::ConfirmRemove, KeyCode::Up | KeyCode::Char('k')) => {
            let limit = crate::ui::removal_scroll_limit(app, area);
            app.removal_scroll = app.removal_scroll.min(limit).saturating_sub(1);
        }
        (app::View::ConfirmRemove, KeyCode::Down | KeyCode::Char('j')) => {
            let limit = crate::ui::removal_scroll_limit(app, area);
            app.removal_scroll = app.removal_scroll.saturating_add(1).min(limit);
        }
        _ => return dispatch_key(app, code, refresh_tx),
    }
    Ok(())
}

/// Dispatch keys shared by the terminal and desktop interfaces.
pub(crate) fn dispatch_key(
    app: &mut App,
    code: KeyCode,
    refresh_tx: &std::sync::mpsc::Sender<Result<RefreshResult>>,
) -> Result<()> {
    match app.current_view {
        app::View::CliSelection => handle_cli_selection(app, code, refresh_tx),
        app::View::EnvInput => handle_env_input(app, code),
        app::View::ProjectPath => {
            handle_project_path_input(app, code);
            if app.current_view == app::View::List && code == KeyCode::Enter {
                app.current_view = app::View::Loading;
                loading::start_refresh_thread(app, refresh_tx);
            }
            Ok(())
        }
        app::View::List => {
            let old_scope = app.mcp_scope;
            handle_list_input(app, code)?;
            if app.current_view == app::View::List && old_scope != app.mcp_scope {
                app.current_view = app::View::Loading;
                loading::start_refresh_thread(app, refresh_tx);
            }
            Ok(())
        }
        app::View::Diff => handle_diff_input(app, code),
        app::View::Filters(choice) => {
            use app::FilterChoice;
            match code {
                KeyCode::Esc | KeyCode::Char('q' | 'f') => app.current_view = app::View::List,
                KeyCode::Up | KeyCode::BackTab | KeyCode::Char('k') => {
                    app.current_view = app::View::Filters(choice.step(-1))
                }
                KeyCode::Down | KeyCode::Tab | KeyCode::Char('j') => {
                    app.current_view = app::View::Filters(choice.step(1))
                }
                KeyCode::Enter | KeyCode::Char(' ') => match choice {
                    FilterChoice::Status(filter) => app.set_component_filter(
                        filter,
                        filter == app::ComponentFilter::Default
                            || !app.component_filter.contains(filter),
                    ),
                    FilterChoice::Visibility(mode) => app.set_hidden_visibility(mode),
                },
                _ => {}
            }
            Ok(())
        }
        app::View::Help => handle_help_input(app, code),
        app::View::ConfirmExit => {
            handle_confirm_exit(app, code);
            Ok(())
        }
        app::View::ConfirmRemove => {
            match code {
                KeyCode::Char('y') => {
                    if let Err(error) = app.confirm_removal() {
                        app.status_message = Some(error.to_string());
                    }
                }
                KeyCode::Esc | KeyCode::Char('n' | 'q') => app.cancel_removal(),
                _ => {}
            }
            Ok(())
        }
        app::View::ConfirmHide => {
            handle_confirm_hide(app, code);
            Ok(())
        }
        app::View::Sources => app.handle_sources_key(code),
        app::View::SourceAddType => app.handle_source_type_key(code),
        app::View::SourceAddMapTo => app.handle_source_map_to_key(code),
        app::View::SourceConfirmRemove => app.handle_source_confirm_key(code),
        app::View::SourceAddUrl
        | app::View::SourceAddBranch
        | app::View::SourceAddPath
        | app::View::SourceAddRoot => app.handle_source_input_key(code),
        _ => Ok(()),
    }
}

/// Handle the SourceSyncing view with non-blocking poll.
pub(crate) fn handle_source_syncing(app: &mut App) -> Result<()> {
    use crossterm::event::poll;
    if poll(Duration::from_millis(100))? {
        if let Some(code) = read_key_press()? {
            if code == KeyCode::Char('q') {
                if let Some(tx) = app.source_sync_cancel_tx.take() {
                    let _ = tx.send(());
                }
                app.source_sync_rx = None;
                app.source_sync_status = Some(app::SyncStatus::Error("Cancelled".to_string()));
                app.current_view = if std::mem::take(&mut app.sync_from_list) {
                    app.status_message = Some("Cancelled".into());
                    app::View::List
                } else {
                    app::View::Sources
                };
            }
        }
    }
    app.tick();
    app.check_source_sync();
    Ok(())
}

fn handle_list_input(app: &mut App, key: KeyCode) -> Result<()> {
    // Global keys (always active regardless of which pane has focus).
    match key {
        KeyCode::Char('R') if app.source_dir.join(crate::source::catalog::BASE).is_file() => {
            app.source_start_sync();
            return Ok(());
        }
        KeyCode::Char('q') => {
            app.should_quit = true;
            return Ok(());
        }
        KeyCode::Char('t') => {
            app.theme.toggle();
            app.status_message = Some(format!("Theme: {}", app.theme.mode().name()));
            return Ok(());
        }
        // Both panes can open the full key reference.
        KeyCode::Char('?') => {
            app.open_help();
            return Ok(());
        }
        // Panes are addressable by number (lazygit convention). The digits come
        // from `FocusArea::shortcut` because each pane's border title prints the
        // same value — a literal here could drift out from under the label.
        // `Tab` stays as the cycling variant.
        KeyCode::Char(c) if c == app::FocusArea::Tabs.shortcut() => {
            app.focus_tabs();
            return Ok(());
        }
        KeyCode::Char(c) if c == app::FocusArea::Content.shortcut() => {
            app.focus_content();
            return Ok(());
        }
        KeyCode::Tab | KeyCode::BackTab => {
            app.toggle_focus();
            return Ok(());
        }
        _ => {}
    }

    // Movement and action keys behave differently per focused pane. Tabs pane
    // is navigation-only; the content pane keeps the full action set.
    match app.focus {
        app::FocusArea::Tabs => handle_tab_focus_keys(app, key),
        app::FocusArea::Content => handle_content_focus_keys(app, key)?,
    }
    Ok(())
}

/// Keys consumed while the tab bar holds focus.
///
/// `h`/`l`/`←`/`→` walk the tab list; `Enter`/`Esc`/`↓`/`j` "commit" the
/// selection by handing focus back to the content pane. `↑`/`k` is a no-op
/// (nothing lives above the tab bar) and is intentionally silent rather
/// than triggering a toggle, so accidental presses don't surprise the user.
fn handle_tab_focus_keys(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('h') | KeyCode::Left => app.prev_tab(),
        KeyCode::Char('l') | KeyCode::Right => app.next_tab(),
        KeyCode::Enter | KeyCode::Esc | KeyCode::Char('j') | KeyCode::Down => app.focus_content(),
        _ => {}
    }
}

/// Keys consumed while the content pane holds focus — the full action set.
/// Digits are absent here on purpose: they belong to the global pane jumps.
fn handle_content_focus_keys(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Char('h') | KeyCode::Left => handle_folder_collapse(app),
        KeyCode::Char('l') | KeyCode::Right => {
            if app.is_cursor_on_folder() {
                app.expand_folder();
            }
        }
        KeyCode::Down | KeyCode::Char('j') => app.next_item(),
        KeyCode::Up | KeyCode::Char('k') => app.prev_item(),
        KeyCode::Char(' ') => app.toggle_selected(),
        KeyCode::Char('a') => app.toggle_all_selected(),
        KeyCode::Char('f') if app.tab.to_component_type().is_some() => {
            app.current_view = app::View::Filters(app::FilterChoice::FIRST)
        }
        KeyCode::Char('x') => app.toggle_folder_visibility(),
        KeyCode::Char('X') => app.hide_selected_folders(),
        KeyCode::Char('H') => app.toggle_show_hidden(),
        KeyCode::Char('E') => app.toggle_all_folders(),
        KeyCode::Enter => handle_enter(app)?,
        KeyCode::Char('d') => app.show_diff()?,
        KeyCode::Char('i') => app.install_selected()?,
        KeyCode::Char('r') => app.request_removal(),
        KeyCode::Char('s') | KeyCode::Char('u') => handle_default_toggle(app, key),
        KeyCode::Char('o') => {
            if app.tab == app::Tab::McpServers {
                app.toggle_mcp_scope();
            }
        }
        // Scoped to this pane rather than to the global block above: in the tab
        // bar `Esc` already means "back to the list", and that inner step has to
        // survive or the outer one would swallow it. Nested `Esc` is also what
        // the user gets elsewhere — the sources screen leaves for the picker on
        // the same key.
        KeyCode::Esc => app.request_exit_to_main(),
        _ => {}
    }
    Ok(())
}

fn handle_folder_collapse(app: &mut App) {
    if app.is_cursor_on_folder() && app.is_current_folder_expanded() {
        app.collapse_folder();
    } else {
        app.collapse_parent_folder();
    }
}

fn handle_enter(app: &mut App) -> Result<()> {
    if app.is_cursor_on_folder() {
        app.toggle_folder_expand();
    } else {
        app.show_diff()?;
    }
    Ok(())
}

fn handle_default_toggle(app: &mut App, key: KeyCode) {
    let result = match (key, app.tab) {
        (KeyCode::Char('s'), app::Tab::OutputStyles) => app.set_default_style(),
        (KeyCode::Char('s'), app::Tab::Statusline) => app.set_statusline(),
        (KeyCode::Char('u'), app::Tab::OutputStyles) => app.unset_default_style(),
        (KeyCode::Char('u'), app::Tab::Statusline) => app.unset_statusline(),
        _ => return,
    };
    if let Err(error) = result {
        app.status_message = Some(format!("Could not update settings. {error:#}"));
    }
}

fn handle_diff_input(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Esc => app.close_diff(),
        KeyCode::Down | KeyCode::Char('j') => app.scroll_diff_down(),
        KeyCode::Up | KeyCode::Char('k') => app.scroll_diff_up(),
        _ => {}
    }
    Ok(())
}

/// Keys consumed by the `?` keybinding reference.
///
/// `?` closes as well as opens, so the key that summoned the box also dismisses
/// it without the user having to remember a second one.
fn handle_help_input(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Char('q') | KeyCode::Char('?') | KeyCode::Esc => app.close_help(),
        KeyCode::Down | KeyCode::Char('j') => app.scroll_help_down(help_max_scroll()),
        KeyCode::Up | KeyCode::Char('k') => app.scroll_help_up(),
        _ => {}
    }
    Ok(())
}

/// Keys consumed by the exit confirmation.
///
/// `y` and nothing else commits, matching the source-removal prompt: `Enter`
/// would be the key the user was already pressing on the list behind the box,
/// and the answer that discards a selection should cost a deliberate reach.
fn handle_confirm_exit(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('y') => app.exit_to_main(),
        KeyCode::Esc | KeyCode::Char('n') => app.cancel_exit(),
        _ => {}
    }
}

fn handle_confirm_hide(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Char('y') => app.confirm_folder_hide(),
        KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('q') => app.cancel_folder_hide(),
        KeyCode::Down | KeyCode::Char('j') | KeyCode::Up | KeyCode::Char('k') => {
            let (width, height) = crossterm::terminal::size().unwrap_or((80, 24));
            let max = crate::ui::confirm_hide::max_scroll(app, width, height);
            if matches!(key, KeyCode::Down | KeyCode::Char('j')) {
                app.scroll_folder_hide_down(max);
            } else {
                app.scroll_folder_hide_up(max);
            }
        }
        _ => {}
    }
}

/// How far the reference can scroll in the terminal as it is right now.
///
/// The bound depends on the terminal height, which `App` has no business
/// knowing, so it is measured here — this module already owns crossterm. A
/// failed query yields 0, which pins the scroll rather than letting it run past
/// content nobody can measure.
fn help_max_scroll() -> u16 {
    let height = crossterm::terminal::size().map(|(_, h)| h).unwrap_or(0);
    crate::ui::help::max_scroll(height)
}

fn handle_cli_selection(
    app: &mut App,
    key: KeyCode,
    refresh_tx: &std::sync::mpsc::Sender<Result<RefreshResult>>,
) -> Result<()> {
    use app::CliChoice;

    match key {
        KeyCode::Up | KeyCode::Char('k') if app.cli_choice != CliChoice::Claude => {
            app.cli_choice = app.cli_choice.previous();
        }
        KeyCode::Down | KeyCode::Char('j') if app.cli_choice != CliChoice::Sources => {
            app.cli_choice = app.cli_choice.next();
        }
        KeyCode::BackTab => app.cli_choice = app.cli_choice.previous(),
        KeyCode::Tab => app.cli_choice = app.cli_choice.next(),
        KeyCode::Enter => confirm_cli_selection(app, refresh_tx)?,
        KeyCode::Char('q') => app.should_quit = true,
        _ => {}
    }
    Ok(())
}

fn confirm_cli_selection(
    app: &mut App,
    refresh_tx: &std::sync::mpsc::Sender<Result<RefreshResult>>,
) -> Result<()> {
    match app.cli_choice {
        app::CliChoice::Claude => {
            app.select_cli(app::TargetCli::Claude)?;
            loading::start_loading_thread(app, refresh_tx);
        }
        app::CliChoice::Codex => {
            app.select_cli(app::TargetCli::Codex)?;
            loading::start_loading_thread(app, refresh_tx);
        }
        app::CliChoice::Sources => {
            app.current_view = app::View::Sources;
        }
    }
    Ok(())
}

fn handle_env_input(app: &mut App, key: KeyCode) -> Result<()> {
    match key {
        KeyCode::Esc => app.env_input_cancel(),
        KeyCode::Enter => app.env_input_submit()?,
        KeyCode::Backspace => app.env_input_backspace(),
        KeyCode::Char(c) => app.env_input_char(c),
        _ => {}
    }
    Ok(())
}

fn handle_project_path_input(app: &mut App, key: KeyCode) {
    match key {
        KeyCode::Esc => app.project_path_cancel(),
        KeyCode::Enter => app.project_path_submit(),
        KeyCode::Backspace => app.project_path_backspace(),
        KeyCode::Char(c) => app.project_path_char(c),
        _ => {}
    }
}

pub(crate) fn print_help() {
    println!("hibi {} - Claude Code Config Installer", fs::VERSION);
    println!();
    println!("Usage: hibi [OPTIONS]");
    println!();
    println!("Options:");
    println!("  -h, --help       Show this help message");
    println!("  -v, --version    Show version");
    println!("      --sync       Sync git sources without a window or TUI");
    println!("      --tui        Launch the terminal installer");
    #[cfg(feature = "gui")]
    println!("      --font-licenses  Show notices for the bundled desktop font");
    println!();
    #[cfg(feature = "gui")]
    println!("Run without options to launch the desktop installer.");
    #[cfg(not(feature = "gui"))]
    println!("Run without options to launch the terminal installer.");
}

/// `hibi --sync`: fetch latest from git sources and print summary, no TUI.
pub(crate) fn run_sync() -> Result<()> {
    let source_dir = source::find_source_dir()?;

    // One-time cleanup of the orphaned bundled-source cache (now package-embedded).
    match source::git::cleanup_bundled_cache() {
        Ok(true) => println!("Removed orphaned bundled cache (~/.hibi/cache/bundled)"),
        Ok(false) => {}
        Err(e) => eprintln!("Warning: failed to clean bundled cache: {}", e),
    }

    println!("Syncing sources...");
    let (_, dummy_rx) = std::sync::mpsc::channel::<()>();
    let report = source::sync_all_sources(&source_dir, &dummy_rx);

    for s in &report.summaries {
        println!("{}", s);
    }
    anyhow::ensure!(!report.had_error, "Some sources could not be synchronized");
    println!("\nRun `hibi` to install changes.");
    Ok(())
}

#[cfg(test)]
mod tests;
