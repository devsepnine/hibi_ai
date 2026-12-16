use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, TryRecvError},
};
use std::thread::{self, JoinHandle};

use std::path::Path;

use super::{SourceEntry, catalog, config, git};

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
pub(crate) struct SourceUpdateChecks {
    catalog_receiver: Option<Receiver<Finding>>,
    git_receiver: Option<Receiver<Finding>>,
    git_worker: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
    catalog_finding: Option<Finding>,
    git_findings: Vec<Finding>,
    synced: Vec<String>,
}

impl SourceUpdateChecks {
    pub fn start(&mut self, bundled: &Path, auto_update: bool, entries: &[SourceEntry]) {
        self.catalog_finding = None;
        self.catalog_receiver = auto_update.then(|| {
            let bundled = bundled.to_owned();
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let mut warnings = Vec::new();
                let result = catalog::check_available(&bundled, &mut warnings);
                let _ = tx.send(Finding::new("Bundled library".into(), result, warnings));
            });
            rx
        });
        self.refresh_git_sources(auto_update, entries);
    }

    pub fn refresh_git_sources(&mut self, auto_update: bool, entries: &[SourceEntry]) {
        self.stop_git();
        self.git_findings.clear();
        self.synced.clear();
        if !auto_update {
            return;
        }
        let entries = entries.to_vec();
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
                    let label = if config::validate_git_url(&url).is_err() {
                        "Git source".to_owned()
                    } else {
                        config::git_label(&url, branch.as_deref())
                    };
                    if tx.send(Finding::new(label, result, Vec::new())).is_err() {
                        return;
                    }
                }
            }
        });
        self.git_worker = Some((cancel, worker));
    }

    pub fn mark_synced(&mut self, entry: Option<&SourceEntry>) {
        match entry {
            None => {
                self.catalog_receiver = None;
                self.catalog_finding =
                    Some(Finding::new("Bundled library".into(), Ok(false), vec![]));
            }
            Some(SourceEntry::Git { url, branch, .. }) => {
                let label = config::git_label(url, branch.as_deref());
                self.git_findings.retain(|finding| finding.source != label);
                self.git_findings
                    .push(Finding::new(label.clone(), Ok(false), vec![]));
                if self.git_receiver.is_some() && !self.synced.contains(&label) {
                    self.synced.push(label);
                }
            }
            Some(SourceEntry::Local { .. }) => (),
        }
    }

    pub fn checking(&self) -> bool {
        self.catalog_receiver.is_some() || self.git_receiver.is_some()
    }

    pub fn poll(&mut self) -> bool {
        if let Some(rx) = &self.git_receiver {
            loop {
                match rx.try_recv() {
                    Ok(finding) if self.synced.contains(&finding.source) => continue,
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

    pub fn available(&self) -> impl Iterator<Item = &str> {
        self.findings()
            .filter(|finding| finding.available)
            .map(|finding| finding.source.as_str())
    }

    pub fn errors(&self) -> impl Iterator<Item = (&str, &str)> {
        self.findings().flat_map(|finding| {
            finding
                .errors
                .iter()
                .map(|error| (finding.source.as_str(), error.as_str()))
        })
    }

    pub fn indicator_label(&self) -> Option<&'static str> {
        if self.available().next().is_some() {
            Some("Source updates available")
        } else if self.errors().next().is_some() {
            Some("Could not check source updates")
        } else {
            None
        }
    }

    pub fn summary(&self, auto_update: bool) -> Option<&'static str> {
        if !auto_update {
            Some("Automatic source update checks are off")
        } else if self.checking() {
            Some("Checking for updates…")
        } else if self.indicator_label().is_none() {
            Some(if self.findings().next().is_some() {
                "Up to date"
            } else {
                "Could not check source updates"
            })
        } else {
            None
        }
    }

    fn stop_git(&mut self) {
        self.git_receiver = None;
        if let Some((cancel, worker)) = self.git_worker.take() {
            cancel.store(true, Ordering::Release);
            let _ = worker.join();
        }
    }
}

impl Drop for SourceUpdateChecks {
    fn drop(&mut self) {
        self.stop_git();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn syncing_one_entry_keeps_other_offers_and_ignores_late_results() {
        let (tx, rx) = mpsc::channel();
        let mut checks = SourceUpdateChecks::default();
        checks.git_receiver = Some(rx);
        let url = "https://example.com/lib.git";
        for branch in ["main", "other"] {
            tx.send(Finding::new(
                config::git_label(url, Some(branch)),
                Ok(true),
                vec![],
            ))
            .unwrap();
        }
        checks.mark_synced(Some(&SourceEntry::Git {
            url: url.into(),
            branch: Some("main".into()),
            root: None,
            map_to: None,
        }));
        checks.poll();
        assert_eq!(
            checks.available().collect::<Vec<_>>(),
            [config::git_label(url, Some("other"))]
        );
    }

    #[test]
    fn a_withdrawn_catalog_offer_also_refreshes_the_open_workspace() {
        let (tx, rx) = mpsc::channel();
        let mut updates = SourceUpdateChecks::default();
        updates.catalog_receiver = Some(rx);
        let (git_tx, git_rx) = mpsc::channel();
        updates.git_receiver = Some(git_rx);
        git_tx
            .send(Finding::new("Git source".into(), Ok(true), vec![]))
            .unwrap();
        assert!(!updates.poll());
        assert_eq!(updates.indicator_label(), Some("Source updates available"));
        updates.refresh_git_sources(false, &[]);
        tx.send(Finding::new("Bundled library".into(), Ok(false), vec![]))
            .unwrap();
        assert!(updates.poll());
        assert_eq!(updates.indicator_label(), None);
        assert!(!updates.poll());
    }
}
