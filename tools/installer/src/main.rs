mod app;
mod cli;
mod component;
mod distribution;
mod exec;
mod fs;
mod loading;
mod mcp;
mod paths;
mod plugin;
mod process_exec;
mod source;
mod target;
mod theme;
mod tree;
mod ui;

use anyhow::{Context, Result};
use crossterm::{
    cursor::{MoveTo, Show},
    event::{self, KeyCode},
    execute,
    terminal::{
        Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
        enable_raw_mode,
    },
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io::{self, IsTerminal};
use std::thread;
use std::time::Duration;

use app::App;
use app::sources::INITIAL_SYNC_NOTICE;
use cli::SourceUpdateChecks;
use loading::ProcessingChannels;

fn main() -> Result<()> {
    cli::forward_staged_git()?;
    let args: Vec<String> = std::env::args().collect();
    let (mut help, mut version, mut sync) = (false, false, false);
    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "--help" | "-h" => help = true,
            "--version" | "-v" => version = true,
            "--sync" => sync = true,
            _ => anyhow::bail!("Unknown argument: {arg}. Run hibi --help for usage."),
        }
    }
    if help {
        cli::print_help();
        return Ok(());
    }

    if version {
        println!("hibi {} (Config Installer)", fs::VERSION);
        return Ok(());
    }

    if sync {
        return cli::run_sync();
    }

    #[cfg(target_os = "linux")]
    let migrated = fs::linux_menu::migrate().unwrap_or_else(|error| {
        eprintln!("Cannot update the Hibi app menu. Run install.sh again: {error:#}");
        None
    });
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        #[cfg(target_os = "linux")]
        if let Some(executable) = migrated
            && ["DISPLAY", "WAYLAND_DISPLAY", "WAYLAND_SOCKET"]
                .iter()
                .any(|key| std::env::var_os(key).is_some_and(|value| !value.is_empty()))
        {
            return exec::open_in_terminal(&executable);
        }
        #[cfg(target_os = "macos")]
        if launched_from_app(&args) {
            return exec::open_in_terminal(&std::env::current_exe()?);
        }
        anyhow::bail!(
            "Hibi requires an interactive terminal. Use --sync for noninteractive bundled sync."
        );
    }
    run_terminal()
}

#[cfg(target_os = "macos")]
fn launched_from_app(args: &[String]) -> bool {
    // Homebrew's app forwards its original argv to the binary in libexec.
    matches!(args, [program] if std::path::Path::new(program).ends_with("Contents/MacOS/hibi"))
}

fn run_terminal() -> Result<()> {
    enable_raw_mode()?;
    let result = std::panic::catch_unwind(|| -> Result<()> {
        let mut stdout = io::stdout();
        execute!(
            stdout,
            EnterAlternateScreen,
            Clear(ClearType::All),
            MoveTo(0, 0)
        )?;
        let backend = CrosstermBackend::new(stdout);
        let mut terminal = Terminal::new(backend)?;
        let (tx, rx) = std::sync::mpsc::channel();
        thread::spawn(move || {
            let _ = tx.send(App::new());
        });

        let mut frame_idx = 0;
        let mut app = loop {
            terminal.draw(|frame| ui::loading_screen::draw(frame, frame_idx))?;
            if let Some(app) = poll_startup(&rx)? {
                break app;
            }
            frame_idx += 1;
            thread::sleep(Duration::from_millis(100));
        };
        run_app(&mut terminal, &mut app)
    })
    .unwrap_or_else(|_| Err(anyhow::anyhow!("Terminal interface stopped unexpectedly")));

    // Attempt every cleanup operation before propagating any application error.
    let raw_result = disable_raw_mode().context("Cannot restore terminal input mode");
    let mut stdout = io::stdout();
    let screen_result = execute!(stdout, LeaveAlternateScreen)
        .context("Cannot leave the alternate terminal screen");
    let cursor_result = execute!(stdout, Show).context("Cannot restore the terminal cursor");
    result.and(raw_result).and(screen_result).and(cursor_result)
}

fn poll_startup(rx: &std::sync::mpsc::Receiver<Result<App>>) -> Result<Option<App>> {
    match rx.try_recv() {
        Ok(result) => result.map(Some),
        Err(std::sync::mpsc::TryRecvError::Empty) => Ok(None),
        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
            anyhow::bail!("Initialization worker stopped unexpectedly");
        }
    }
}

fn run_app<B: ratatui::backend::Backend>(terminal: &mut Terminal<B>, app: &mut App) -> Result<()>
where
    <B as ratatui::backend::Backend>::Error: Send + Sync + 'static,
{
    let mut channels = ProcessingChannels::new();
    let mut updates = SourceUpdateChecks::default();
    updates.start(&app.source_dir, app.source_auto_update, &app.source_entries);
    let mut detail_scroll = None;
    loop {
        if updates.poll() && app.target_cli.is_some() && app.current_view != app::View::Loading {
            app.refresh_pending_notice();
        }
        let notice = source_update_notice(app, &updates);
        let (area, max_detail_scroll) =
            draw_terminal_workspace(terminal, app, &updates, detail_scroll, notice)?;

        match app.current_view {
            app::View::Installing => loading::handle_installing_view(app, &mut channels)?,
            app::View::Loading => {
                loading::handle_loading_view(app, &channels.refresh_rx)?;
                show_workspace_loading_error(terminal, app)?;
            }
            app::View::Preflighting => loading::handle_preflighting_view(app, &mut channels)?,
            app::View::SourceSyncing => {
                if let Err(error) = poll_terminal_source_sync(app, &mut updates) {
                    if app.current_view != app::View::SourceAddMapTo {
                        return Err(error);
                    }
                    show_source_error(terminal, app, &error)?;
                }
            }
            _ => {
                if updates.checking() && !event::poll(Duration::from_millis(100))? {
                    continue;
                }
                if let Some(code) = cli::read_key_press()? {
                    if let Some(scroll) = detail_scroll {
                        detail_scroll = message_scroll(code, scroll, max_detail_scroll);
                        continue;
                    }
                    if code == KeyCode::Char('U') && notice.is_some() {
                        detail_scroll = Some(0);
                        continue;
                    }
                    if code == KeyCode::Char('i')
                        && app.current_view == app::View::Sources
                        && let Some(status) = &app.source_sync_status
                    {
                        let (message, color) = match status {
                            app::SyncStatus::Success(message) => (message, app.theme.success()),
                            app::SyncStatus::Warning(message) => (message, app.theme.warning()),
                            app::SyncStatus::Error(message) => (message, app.theme.error()),
                        };
                        show_terminal_message(
                            terminal,
                            app,
                            " Source sync result ",
                            message,
                            color,
                        )?;
                        continue;
                    }
                    let view = app.current_view;
                    if let Err(error) =
                        cli::dispatch_terminal_key(app, code, area, &channels.refresh_tx)
                    {
                        match view {
                            app::View::SourceConfirmRemove => app.current_view = app::View::Sources,
                            app::View::SourceAddMapTo => {}
                            _ => return Err(error),
                        }
                        show_source_error(terminal, app, &error)?;
                    }
                }
            }
        }

        if app.should_quit {
            return Ok(());
        }
    }
}

fn poll_terminal_source_sync(app: &mut App, updates: &mut SourceUpdateChecks) -> Result<()> {
    let manual = app.source_sync_cancel_tx.is_some();
    let auto_update = app.source_auto_update;
    let synced = cli::handle_source_syncing(app)?;
    if app.current_view != app::View::SourceSyncing {
        if manual {
            if synced {
                updates.mark_synced(
                    app.source_list_index
                        .checked_sub(1)
                        .and_then(|i| app.source_entries.get(i)),
                );
            }
        } else if auto_update != app.source_auto_update {
            updates.start(&app.source_dir, app.source_auto_update, &app.source_entries);
        } else {
            updates.refresh_git_sources(app.source_auto_update, &app.source_entries);
        }
    }
    Ok(())
}

fn draw_terminal_workspace<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &App,
    updates: &SourceUpdateChecks,
    detail_scroll: Option<usize>,
    notice: Option<&str>,
) -> Result<(ratatui::layout::Rect, usize)>
where
    B::Error: Send + Sync + 'static,
{
    let mut max_detail_scroll = 0;
    let area = terminal
        .draw(|frame| {
            if let Some(scroll) = detail_scroll {
                ui::draw(frame, app, None);
                max_detail_scroll = ui::render_message(
                    frame,
                    app,
                    " Source update details ",
                    &source_update_details(app, updates),
                    scroll,
                    app.theme.text_primary(),
                );
            } else {
                ui::draw(frame, app, notice);
            }
        })?
        .area;
    Ok((area, max_detail_scroll))
}

fn show_workspace_loading_error<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &App,
) -> Result<()>
where
    B::Error: Send + Sync + 'static,
{
    if !app.should_quit
        && app.current_view == app::View::CliSelection
        && let Some(message) = app.status_message.as_deref()
    {
        show_terminal_message(
            terminal,
            app,
            " Workspace loading ",
            message,
            app.theme.error(),
        )?;
    }
    Ok(())
}

fn workspace_sync_issue(app: &App) -> Option<(&'static str, &str)> {
    if app.current_view != app::View::List {
        return None;
    }
    match app.source_sync_status.as_ref()? {
        app::SyncStatus::Error(message) => Some(("Source sync errors", message)),
        app::SyncStatus::Warning(message) => Some(("Workspace warnings", message)),
        app::SyncStatus::Success(_) => None,
    }
}

fn source_update_notice(app: &App, checks: &SourceUpdateChecks) -> Option<&'static str> {
    if !app.can_sync_sources() {
        return None;
    }
    checks
        .indicator_label()
        .or_else(|| app.source_needs_initial_sync.then_some(INITIAL_SYNC_NOTICE))
        .or_else(|| workspace_sync_issue(app).map(|(label, _)| label))
        .or_else(|| {
            (app.current_view == app::View::List && app.workspace_update_notice.is_some())
                .then_some("Content update details")
        })
}

fn source_update_details(app: &App, checks: &SourceUpdateChecks) -> String {
    let mut lines = Vec::new();
    if let Some(summary) = checks.summary(app.source_auto_update) {
        lines.push(summary.to_owned());
    }
    let available = checks.available().collect::<Vec<_>>();
    if !available.is_empty() {
        lines.push("Source updates available. Press R after closing to choose a source.".into());
        lines.extend(available.into_iter().map(str::to_owned));
    }
    lines.extend(
        checks
            .errors()
            .map(|(source, error)| format!("{source}: {error}")),
    );
    if app.source_needs_initial_sync {
        lines.push(format!(
            "{INITIAL_SYNC_NOTICE}. Press R after closing to choose a source."
        ));
    }
    if app.current_view == app::View::List
        && let Some(notice) = &app.workspace_update_notice
    {
        lines.push(notice.clone());
    }
    if let Some((label, message)) = workspace_sync_issue(app) {
        lines.push(label.into());
        lines.extend(message.split("; ").map(str::to_owned));
    }
    lines.join("\n")
}

fn show_source_error<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &App,
    error: &anyhow::Error,
) -> Result<()>
where
    B::Error: Send + Sync + 'static,
{
    let mut message = String::from("Could not save source settings.");
    for cause in error.chain() {
        message.push('\n');
        message.push_str(&cause.to_string());
    }
    show_terminal_message(
        terminal,
        app,
        " Source settings ",
        &message,
        app.theme.error(),
    )
}

fn show_terminal_message<B: ratatui::backend::Backend>(
    terminal: &mut Terminal<B>,
    app: &App,
    title: &str,
    message: &str,
    color: ratatui::style::Color,
) -> Result<()>
where
    B::Error: Send + Sync + 'static,
{
    let mut scroll = 0usize;
    loop {
        let mut max_scroll = 0;
        terminal.draw(|f| {
            ui::draw(f, app, None);
            max_scroll = ui::render_message(f, app, title, message, scroll, color);
        })?;
        if let Some(code) = cli::read_key_press()? {
            let Some(next) = message_scroll(code, scroll, max_scroll) else {
                return Ok(());
            };
            scroll = next;
        }
    }
}

fn message_scroll(key: KeyCode, scroll: usize, max_scroll: usize) -> Option<usize> {
    let scroll = scroll.min(max_scroll);
    Some(match key {
        KeyCode::Enter | KeyCode::Esc => return None,
        KeyCode::Down | KeyCode::Char('j') => (scroll + 1).min(max_scroll),
        KeyCode::Up | KeyCode::Char('k') => scroll.saturating_sub(1),
        _ => scroll,
    })
}

#[cfg(test)]
mod startup_tests {
    use super::*;

    #[cfg(target_os = "macos")]
    #[test]
    fn only_an_app_launch_without_options_requests_terminal() {
        let app = "/Applications/Hibi.app/Contents/MacOS/hibi";
        assert!(launched_from_app(&[app.into()]));
        assert!(!launched_from_app(&[app.into(), "--sync".into()]));
        assert!(!launched_from_app(&[
            "/opt/homebrew/opt/hibi/libexec/hibi".into()
        ]));
    }

    #[test]
    fn startup_worker_disconnect_is_an_error_instead_of_an_endless_spinner() {
        let (tx, rx) = std::sync::mpsc::channel();
        drop(tx);
        let error = poll_startup(&rx)
            .err()
            .expect("worker disconnect must fail");
        assert!(
            error
                .to_string()
                .contains("Initialization worker stopped unexpectedly")
        );
    }

    #[test]
    fn startup_errors_keep_the_original_reason() {
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(Err(anyhow::anyhow!("Cannot find source directory")))
            .unwrap();
        let error = poll_startup(&rx)
            .err()
            .expect("startup error must propagate");
        assert!(error.to_string().contains("Cannot find source directory"));
    }
}
