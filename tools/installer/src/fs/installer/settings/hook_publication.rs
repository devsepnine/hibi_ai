use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use crate::source::GitCacheWriteLocks;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{read_settings_file, stage_settings_file, write_settings_file};

#[derive(Serialize, Deserialize)]
pub(super) struct Publication {
    previous_receipt: Value,
    next_receipt: Value,
    events: BTreeMap<String, EventChange>,
}

#[derive(Serialize, Deserialize)]
struct EventChange {
    before: Option<Value>,
    after: Option<Value>,
}

pub(super) fn pending(receipt: &Path) -> PathBuf {
    receipt.with_extension("pending")
}

impl Publication {
    pub(super) fn new(
        previous_receipt: Value,
        next_receipt: Value,
        old_hooks: Option<&Value>,
        new_settings: Option<&Value>,
    ) -> Self {
        let mut events = BTreeMap::new();
        if let Some(settings) = new_settings {
            let before = old_hooks.and_then(Value::as_object);
            let after = settings.get("hooks").and_then(Value::as_object);
            for name in before.into_iter().chain(after).flat_map(|map| map.keys()) {
                let previous = before.and_then(|map| map.get(name));
                let next = after.and_then(|map| map.get(name));
                if previous != next {
                    events.insert(
                        name.clone(),
                        EventChange {
                            before: previous.cloned(),
                            after: next.cloned(),
                        },
                    );
                }
            }
        }
        Self {
            previous_receipt,
            next_receipt,
            events,
        }
    }

    pub(super) fn publish(
        &self,
        receipt: &Path,
        settings: &Path,
        updated: Option<&Value>,
    ) -> Result<()> {
        fs::create_dir_all(
            receipt
                .parent()
                .context("Missing hook registration directory")?,
        )?;
        let next_receipt = stage_settings_file(receipt, &self.next_receipt)?;
        let pending = pending(receipt);
        write_settings_file(&pending, &serde_json::to_value(self)?)?;

        if let Some(updated) = updated {
            write_settings_file(settings, updated)?;
        }
        #[cfg(test)]
        crate::exec::test_support::pause("hook-receipt")?;
        next_receipt.persist(receipt).with_context(|| {
            format!(
                "Cannot replace hook registration record {}",
                receipt.display()
            )
        })?;
        fs::remove_file(pending)?;
        Ok(())
    }
}

pub(super) fn recover_all(directory: &Path, settings: &Value) -> Result<()> {
    let _directory = GitCacheWriteLocks::new(&[directory])?;
    let paths = match fs::read_dir(directory) {
        Ok(paths) => paths,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error).context("Cannot read the hook registration directory"),
    };
    for path in paths {
        let path = path?.path();
        if path
            .extension()
            .is_some_and(|extension| extension == "pending")
        {
            recover(&path.with_extension("json"), settings)?;
        }
    }
    Ok(())
}

fn recover(receipt: &Path, settings: &Value) -> Result<()> {
    let pending = pending(receipt);
    let _cache = GitCacheWriteLocks::with_reads(
        &[receipt, &pending],
        &[receipt
            .parent()
            .context("Missing hook registration directory")?],
    )?;
    let contents = match fs::read(&pending) {
        Ok(contents) => contents,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(error).with_context(|| format!("Cannot read {}", pending.display()));
        }
    };
    let change: Publication = serde_json::from_slice(&contents)
        .with_context(|| format!("Invalid hook publication record {}", pending.display()))?;
    let current = read_settings_file(receipt)?;
    anyhow::ensure!(
        current == change.previous_receipt || current == change.next_receipt,
        "Hook registration record changed during an interrupted installation: {}",
        receipt.display()
    );
    let actual = |event: &str| settings.get("hooks").and_then(|hooks| hooks.get(event));
    if change
        .events
        .iter()
        .all(|(event, change)| actual(event) == change.after.as_ref())
    {
        if current != change.next_receipt {
            write_settings_file(receipt, &change.next_receipt)?;
        }
    } else {
        anyhow::ensure!(
            current == change.previous_receipt
                && change
                    .events
                    .iter()
                    .all(|(event, change)| actual(event) == change.before.as_ref()),
            "Hook events changed during an interrupted installation: {}",
            pending.display()
        );
    }
    fs::remove_file(pending)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn interrupted_hook_publication_recovers_in_new_process() -> Result<()> {
        use crate::exec::test_support::{self, PausedPublication};
        let Some((root, role)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            let root = fixture.path();
            let dest = root.join(".claude");
            fs::create_dir(&dest)?;
            let settings = dest.join("settings.json");
            let custom = json!([{"hooks":[{"type":"command","command":"user-hook"}]}]);
            write_settings_file(
                &settings,
                &json!({"env":{"KEEP":"user"},"hooks":{"Stop":custom}}),
            )?;
            let test = std::thread::current();
            let test = test.name().context("Missing test name")?;
            let mut writer = PausedPublication::start(test, root, "hook-receipt")?;
            let mut current = read_settings_file(&settings)?;
            assert_eq!(current["hooks"]["PreToolUse"][0]["hooks"][0]["timeout"], 17);
            writer.interrupt()?;
            current["env"]["LATER"] = json!("preserve");
            write_settings_file(&settings, &current)?;
            test_support::run(test, root, "recover")?;
            assert_eq!(read_settings_file(&settings)?, current);
            let command = current["hooks"]["PreToolUse"][0]["hooks"][0]["command"]
                .as_str()
                .context("Missing published hook command")?;
            let receipt = super::super::hook_receipt_path(&dest, command);
            assert_eq!(
                read_settings_file(&receipt)?["fixture"]["event"],
                "PreToolUse"
            );
            assert!(!pending(&receipt).exists());
            test_support::run(test, root, "remove")?;
            assert_eq!(
                read_settings_file(&settings)?,
                json!({
                    "env":{"KEEP":"user","LATER":"preserve"},"hooks":{"Stop":custom}
                })
            );
            return Ok(());
        };
        let config = crate::component::HookConfig {
            name: "fixture".into(),
            event: "PreToolUse".into(),
            hook_type: "command".into(),
            timeout: Some(17),
            description: None,
            deprecated: None,
        };
        let dest = root.join(".claude");
        if role == "remove" {
            return super::super::unregister_hook_from_settings(&dest, &config);
        }
        super::super::register_hook_in_settings(&dest, "fixture", &config, None)
    }

    #[test]
    fn recovery_uses_the_published_hook_events_and_preserves_unrelated_edits() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let receipt = directory.path().join("receipt.json");
        let before = json!({"hooks": {"PreToolUse": [{"owned": true}]}});
        let after = json!({"hooks": {"PostToolUse": [{"owned": true}]}});
        let old = json!({"example": {"event": "PreToolUse"}});
        let new = json!({"example": {"event": "PostToolUse"}});
        let interrupted =
            Publication::new(old.clone(), new.clone(), before.get("hooks"), Some(&after));
        write_settings_file(&receipt, &old)?;

        write_settings_file(&pending(&receipt), &serde_json::to_value(&interrupted)?)?;
        recover_all(directory.path(), &before)?;
        assert_eq!(read_settings_file(&receipt)?, old);
        assert!(!pending(&receipt).exists());

        write_settings_file(&pending(&receipt), &serde_json::to_value(&interrupted)?)?;
        let mut edited = after;
        edited["hooks"]["Stop"] = json!([{"user": true}]);
        recover_all(directory.path(), &edited)?;
        assert_eq!(read_settings_file(&receipt)?, new);
        assert!(!pending(&receipt).exists());
        Ok(())
    }

    #[test]
    fn recovery_preserves_a_concurrent_edit_to_an_affected_event() -> Result<()> {
        let directory = tempfile::tempdir()?;
        let receipt = directory.path().join("receipt.json");
        let before = json!({"hooks": {"PreToolUse": [{"owned": true}]}});
        let after = json!({"hooks": {"PostToolUse": [{"owned": true}]}});
        let current = json!({"hooks": {"PreToolUse": [{"owned": true}, {"user": true}]}});
        let old = json!({"example": {"event": "PreToolUse"}});
        let new = json!({"example": {"event": "PostToolUse"}});
        let interrupted = Publication::new(old.clone(), new, before.get("hooks"), Some(&after));
        write_settings_file(&receipt, &old)?;
        write_settings_file(&pending(&receipt), &serde_json::to_value(interrupted)?)?;
        let error = recover_all(directory.path(), &current).unwrap_err();
        assert!(error.to_string().contains("Hook events changed"));
        assert_eq!(read_settings_file(&receipt)?, old);
        assert!(pending(&receipt).exists());
        Ok(())
    }
}
