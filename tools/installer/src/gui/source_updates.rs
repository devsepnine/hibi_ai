use crossterm::event::KeyCode;
use iced::widget::{button, column, container, operation, scrollable, text};
use iced::{Element, Fill, Task};

use super::{Language, Message, styles};
use crate::app::{App, sources::INITIAL_SYNC_NOTICE};
use crate::source::updates::SourceUpdateChecks;

#[derive(Default)]
pub(super) struct SourceUpdates {
    pub(super) checks: SourceUpdateChecks,
    pub(super) details_open: bool,
}

impl SourceUpdates {
    pub fn start(&mut self, app: &App) {
        self.checks
            .start(&app.source_dir, app.source_auto_update, &app.source_entries);
    }

    pub fn indicator(&self, lang: Language, app: &App) -> Option<Element<'_, Message>> {
        let label = self.checks.indicator_label().or_else(|| {
            (app.can_sync_sources() && app.source_needs_initial_sync).then_some(INITIAL_SYNC_NOTICE)
        })?;
        Some(
            button(text(lang.text(label)).size(12))
                .padding([4, 8])
                .style(styles::secondary)
                .on_press(Message::SourceUpdateDetails(true))
                .into(),
        )
    }

    pub fn details(&self, lang: Language, app: &App) -> Element<'_, Message> {
        let has_updates = self.checks.available().next().is_some();
        let has_errors = self.checks.errors().next().is_some();
        let mut details = column![].spacing(8);
        if let Some(summary) = self.checks.summary(app.source_auto_update) {
            let mut label = text(lang.text(summary));
            if self.checks.checking() {
                label = label.style(styles::muted);
            }
            details = details.push(label);
        }
        if app.source_needs_initial_sync {
            details = details.push(text(lang.text(INITIAL_SYNC_NOTICE)).size(16));
        }
        if has_updates {
            details = details.push(text(lang.text("Source updates available")).size(16));
        }
        for source in self.checks.available() {
            details = details.push(
                text(lang.text(source))
                    .size(14)
                    .wrapping(text::Wrapping::WordOrGlyph),
            );
        }
        if has_errors {
            details = details.push(text(lang.text("Could not check source updates")).size(16));
        }
        for (source, error) in self.checks.errors() {
            details = details.push(
                text(format!("{}: {}", lang.text(source), lang.notice(error)))
                    .size(14)
                    .wrapping(text::Wrapping::WordOrGlyph),
            );
        }
        let sync = (app.can_sync_sources()
            && (has_updates || has_errors || app.source_needs_initial_sync))
            .then(|| super::key_button(lang.text("Sync all"), KeyCode::Char('R')));
        column![
            text(lang.text("Source update details")).size(28),
            container(
                scrollable(details.width(Fill))
                    .id("source-update-details")
                    .spacing(8)
                    .height(Fill)
            )
            .padding(18)
            .style(styles::surface)
            .height(Fill),
            sync,
        ]
        .spacing(14)
        .into()
    }

    pub fn key(&mut self, key: KeyCode) -> Task<Message> {
        let y = match key {
            KeyCode::Up | KeyCode::Char('k') => -32.0,
            KeyCode::Down | KeyCode::Char('j') => 32.0,
            KeyCode::Esc => {
                self.details_open = false;
                return Task::none();
            }
            _ => return Task::none(),
        };
        operation::scroll_by(
            "source-update-details",
            operation::AbsoluteOffset { x: 0.0, y },
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rechecking_after_sync_keeps_open_details() {
        let mut app = crate::app::test_support::fresh_app();
        app.source_auto_update = true;
        let mut updates = SourceUpdates::default();
        updates.details_open = true;
        updates.start(&app);
        assert!(updates.details_open);
        assert!(updates.checks.checking());
    }
}
