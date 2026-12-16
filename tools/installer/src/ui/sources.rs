use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::app::{App, SyncStatus, View};
use crate::source::SourceEntry;

/// Render the full-screen Sources management view.
pub fn render(f: &mut Frame, app: &App, area: Rect) {
    const MAX_RESULT_ROWS: usize = 4;
    const MIN_LIST_ROWS: u16 = 3;
    let status_lines = app
        .source_sync_status
        .as_ref()
        .map(|s| match s {
            SyncStatus::Success(msg) | SyncStatus::Warning(msg) | SyncStatus::Error(msg) => {
                msg.split("; ").count()
            }
        })
        .unwrap_or(0);
    let footer_height = (3
        + status_lines.min(MAX_RESULT_ROWS) as u16
        + u16::from(app.current_view == View::Sources && app.source_sync_status.is_some()))
    .min(area.height.saturating_sub(MIN_LIST_ROWS));

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(0), Constraint::Length(footer_height)])
        .split(area);

    render_list(f, app, chunks[0]);
    render_footer(f, app, chunks[1]);
}

fn render_list(f: &mut Frame, app: &App, area: Rect) {
    let mut items = Vec::new();

    // Index 0: bundled source (always present, read-only)
    let bundled_style = if app.source_list_index == 0 {
        Style::default()
            .fg(app.theme.selection_fg())
            .bg(app.theme.selection_bg())
    } else {
        Style::default().fg(app.theme.text_muted())
    };
    items.push(ListItem::new(Line::from(vec![
        Span::styled("  bundled", bundled_style),
        Span::styled("  [Built-in]", Style::default().fg(app.theme.text_muted())),
    ])));

    // User-configured entries
    for (i, entry) in app.source_entries.iter().enumerate() {
        let display_idx = i + 1; // +1 because bundled is index 0
        let is_selected = app.source_list_index == display_idx;

        let (label, kind_tag, extra) = match entry {
            SourceEntry::Git { url, branch, .. } => {
                let branch_str = branch.as_deref().unwrap_or("");
                let extra = if branch_str.is_empty() {
                    String::new()
                } else {
                    format!(" {}", branch_str)
                };
                (url.as_str(), "[Git]", extra)
            }
            SourceEntry::Local { path, .. } => {
                (path.to_str().unwrap_or("?"), "[Local]", String::new())
            }
        };

        let base_style = if is_selected {
            Style::default()
                .fg(app.theme.selection_fg())
                .bg(app.theme.selection_bg())
        } else {
            Style::default().fg(app.theme.text_primary())
        };

        let kind_color = match entry {
            SourceEntry::Git { .. } => app.theme.accent_primary(),
            SourceEntry::Local { .. } => app.theme.success(),
        };

        let mut spans = vec![
            Span::styled(format!("  {}", label), base_style),
            Span::styled(format!("  {}", kind_tag), Style::default().fg(kind_color)),
        ];
        if !extra.is_empty() {
            spans.push(Span::styled(
                extra,
                Style::default().fg(app.theme.text_muted()),
            ));
        }
        let (SourceEntry::Git { root, map_to, .. } | SourceEntry::Local { root, map_to, .. }) =
            entry;
        if let Some(root) = root {
            spans.push(Span::styled(format!(" /{root}"), base_style));
        }
        if let Some(kind) = map_to {
            spans.push(Span::styled(format!(" → {kind}"), base_style));
        }
        if entry.is_stale(&app.sources) {
            spans.push(Span::styled(
                " (stale)",
                Style::default().fg(app.theme.warning()),
            ));
        }

        items.push(ListItem::new(Line::from(spans)));
    }

    let list = List::new(items).block(
        Block::default()
            .title(" Sources ")
            .title_style(
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            )
            .borders(Borders::ALL)
            .border_style(Style::default().fg(app.theme.border())),
    );

    let mut state = ListState::default().with_selected(Some(app.source_list_index));
    f.render_stateful_widget(list, area, &mut state);
}

fn render_footer(f: &mut Frame, app: &App, area: Rect) {
    let help_line = if app.current_view == View::SourceSyncing {
        if app.source_sync_cancel_tx.is_some() && !app.source_cancelling {
            "[q] Cancel sync"
        } else {
            ""
        }
    } else if app.sync_from_list {
        "[Enter]Sync selected  [Esc]Back"
    } else if app.source_list_index == 0 {
        "[a]Add  [f]Sync selected  [Esc]Back"
    } else {
        "[a]Add  [e]Edit  [r]Remove  [f]Sync selected  [Esc]Back"
    };

    let help_style = Style::default().fg(app.theme.text_muted());
    let mut lines = vec![Line::from(Span::styled(help_line, help_style))];
    if app.current_view == View::Sources && app.source_sync_status.is_some() {
        lines.push(Line::from(Span::styled("[i]Result details", help_style)));
    }

    if let Some(status) = &app.source_sync_status {
        let (color, text) = match status {
            SyncStatus::Success(msg) => (app.theme.accent_secondary(), msg.as_str()),
            SyncStatus::Warning(msg) => (app.theme.warning(), msg.as_str()),
            SyncStatus::Error(msg) => (app.theme.error(), msg.as_str()),
        };
        for part in text.split("; ") {
            lines.push(Line::from(Span::styled(
                part.to_string(),
                Style::default().fg(color),
            )));
        }
    }

    let footer = Paragraph::new(lines)
        .wrap(ratatui::widgets::Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::TOP)
                .border_style(Style::default().fg(app.theme.border())),
        );

    f.render_widget(footer, area);
}
