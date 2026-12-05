use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
use std::thread::{self, JoinHandle};

use crossterm::event::KeyCode;
use iced::widget::{Space, button, column, container, operation, row, scrollable, text};
use iced::{Element, Fill, Task};

use super::{Language, Message, styles};
use crate::app::App;
use crate::source::{SourceEntry, catalog, git};

struct Finding {
    source: String,
    available: bool,
    errors: Vec<String>,
}

impl Finding {
    fn new(source: String, result: anyhow::Result<bool>, mut errors: Vec<String>) -> Self {
        let available = result.unwrap_or_else(|error| {
            errors.push(format!("{error:#}"));
            false
        });
        Self {
            source,
            available,
            errors,
        }
    }
}

#[derive(Default)]
pub(super) struct SourceUpdates {
    catalog_receiver: Option<Receiver<Finding>>,
    git_receiver: Option<Receiver<Finding>>,
    git_worker: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
    catalog_finding: Option<Finding>,
    git_findings: Vec<Finding>,
    pub(super) details_open: bool,
}

impl SourceUpdates {
    pub fn start(&mut self, app: &App) {
        self.catalog_finding = None;
        self.catalog_receiver = app.source_auto_update.then(|| {
            let bundled = app.source_dir.clone();
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let mut warnings = Vec::new();
                let result = catalog::check_available(&bundled, &mut warnings);
                let _ = tx.send(Finding::new("Bundled library".into(), result, warnings));
            });
            rx
        });
        self.refresh_git_sources(app);
    }

    pub fn refresh_git_sources(&mut self, app: &App) {
        self.stop_git();
        self.git_findings.clear();
        if !app.source_auto_update {
            return;
        }
        let entries = app.source_entries.clone();
        let (tx, rx) = mpsc::channel();
        self.git_receiver = Some(rx);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&cancel);
        let worker = thread::spawn(move || {
            for entry in entries {
                if flag.load(Ordering::Acquire) {
                    return;
                }
                if let SourceEntry::Git { url, branch, .. } = entry {
                    let result = git::update_available(&url, branch.as_deref(), &flag);
                    let label = if crate::source::config::validate_git_url(&url).is_err() {
                        "Git source".to_owned()
                    } else {
                        crate::source::config::git_label(&url, branch.as_deref())
                    };
                    if tx.send(Finding::new(label, result, Vec::new())).is_err() {
                        return;
                    }
                }
            }
        });
        self.git_worker = Some((cancel, worker));
    }

    pub fn checking(&self) -> bool {
        self.catalog_receiver.is_some() || self.git_receiver.is_some()
    }

    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.git_receiver {
            loop {
                match rx.try_recv() {
                    Ok(finding) => self.git_findings.push(finding),
                    Err(TryRecvError::Empty) => break,
                    Err(TryRecvError::Disconnected) => {
                        self.git_receiver = None;
                        break;
                    }
                }
            }
        }
        let Some(rx) = &self.catalog_receiver else {
            return false;
        };
        match rx.try_recv() {
            Ok(finding) => {
                self.catalog_finding = Some(finding);
                self.catalog_receiver = None;
                true
            }
            Err(TryRecvError::Disconnected) => {
                self.catalog_receiver = None;
                false
            }
            Err(TryRecvError::Empty) => false,
        }
    }

    fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.catalog_finding.iter().chain(&self.git_findings)
    }

    fn available(&self) -> impl Iterator<Item = &str> {
        self.findings()
            .filter(|finding| finding.available)
            .map(|finding| finding.source.as_str())
    }

    fn errors(&self) -> impl Iterator<Item = (&str, &str)> {
        self.findings().flat_map(|finding| {
            finding
                .errors
                .iter()
                .map(|error| (finding.source.as_str(), error.as_str()))
        })
    }

    pub fn indicator(&self, lang: Language) -> Option<Element<'_, Message>> {
        let label = if self.available().next().is_some() {
            "Source updates available"
        } else if self.errors().next().is_some() {
            "Could not check source updates"
        } else {
            return None;
        };
        Some(
            button(text(lang.text(label)).size(12))
                .padding([4, 8])
                .style(styles::secondary)
                .on_press(Message::SourceUpdateDetails(true))
                .into(),
        )
    }

    pub fn details(&self, lang: Language, auto_update: bool) -> Element<'_, Message> {
        let has_updates = self.available().next().is_some();
        let has_errors = self.errors().next().is_some();
        let mut details = column![].spacing(8);
        if !auto_update {
            details = details.push(text(lang.text("Automatic source update checks are off")));
        } else if self.checking() {
            details = details.push(text(lang.text("Checking for updates…")).style(styles::muted));
        } else if !has_updates && !has_errors {
            let label = if self.findings().next().is_some() {
                "Up to date"
            } else {
                "Could not check source updates"
            };
            details = details.push(text(lang.text(label)));
        }
        if has_updates {
            details = details.push(text(lang.text("Source updates available")).size(16));
        }
        for source in self.available() {
            details = details.push(
                text(lang.text(source))
                    .size(14)
                    .wrapping(text::Wrapping::WordOrGlyph),
            );
        }
        if has_errors {
            details = details.push(text(lang.text("Could not check source updates")).size(16));
        }
        for (source, error) in self.errors() {
            details = details.push(
                text(format!("{}: {}", lang.text(source), lang.notice(error)))
                    .size(14)
                    .wrapping(text::Wrapping::WordOrGlyph),
            );
        }
        column![
            row![
                text(lang.text("Source update details")).size(28),
                Space::new().width(Fill),
                button(lang.text("Back"))
                    .padding([10, 16])
                    .style(styles::secondary)
                    .on_press(Message::SourceUpdateDetails(false)),
            ]
            .align_y(iced::Center),
            container(
                scrollable(details.width(Fill))
                    .id("source-update-details")
                    .spacing(8)
                    .height(Fill)
            )
            .padding(18)
            .style(styles::surface)
            .height(Fill),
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
    fn stop_git(&mut self) {
        self.git_receiver = None;
        if let Some((cancel, worker)) = self.git_worker.take() {
            cancel.store(true, Ordering::Release);
            let _ = worker.join();
        }
    }
}

impl Drop for SourceUpdates {
    fn drop(&mut self) {
        self.stop_git();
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
        assert!(updates.checking());
    }

    #[test]
    fn a_withdrawn_catalog_offer_also_refreshes_the_open_workspace() {
        let (tx, rx) = mpsc::channel();
        let mut updates = SourceUpdates::default();
        updates.catalog_receiver = Some(rx);
        let (git_tx, git_rx) = mpsc::channel();
        updates.git_receiver = Some(git_rx);
        git_tx
            .send(Finding::new("Git source".into(), Ok(true), vec![]))
            .unwrap();
        assert!(!updates.poll());
        let app = crate::app::test_support::fresh_app();
        updates.refresh_git_sources(&app);
        tx.send(Finding::new("Bundled library".into(), Ok(false), vec![]))
            .unwrap();
        assert!(updates.poll());
        assert!(!updates.poll());
    }
}
