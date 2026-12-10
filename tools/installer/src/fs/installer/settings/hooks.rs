use anyhow::{Context, Result};
use serde_json::{Map, Value};
use std::path::Path;

use crate::component::HookConfig;

use super::{edit_hook_records, hook_publication, hook_receipt_path, read_settings_file};

enum PreviousEdit {
    Kept,
    Removed,
    Replaced,
}

fn hook_exists_in_array(arr: &[Value], hook_command: &str) -> bool {
    arr.iter().any(|item| {
        item.get("hooks")
            .and_then(|h| h.as_array())
            .map(|hooks_arr| {
                hooks_arr.iter().any(|hook| {
                    hook.get("command")
                        .and_then(|c| c.as_str())
                        .map(|cmd| cmd == hook_command)
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    })
}

fn build_hook_entry(config: &HookConfig, hook_command: &str) -> Value {
    let mut hook_entry = serde_json::json!({
        "type": config.hook_type,
        "command": hook_command
    });
    if let Some(timeout) = config.timeout {
        hook_entry["timeout"] = serde_json::json!(timeout);
    }
    serde_json::json!({
        "hooks": [hook_entry]
    })
}

pub(in crate::fs::installer) fn register_hook_in_settings(
    dest_dir: &Path,
    name: &str,
    config: &HookConfig,
    inventory: Option<&[String]>,
) -> Result<()> {
    let command = config.hook_command_path(dest_dir);
    let desired = build_hook_entry(config, &command);

    edit_hook_records(dest_dir, &command, |settings, records| {
        let hooks = settings
            .as_object_mut()
            .context("Expected a settings object")?
            .entry("hooks")
            .or_insert_with(|| serde_json::json!({}))
            .as_object_mut()
            .context("Expected a hooks object")?;
        let prior_name = if records.contains_key(name) {
            Some(name)
        } else {
            renamed_hook_owner(records, inventory)
        };
        let previous =
            update_previous_registration(hooks, records, prior_name, &config.event, &desired);
        let mut changed = !matches!(previous, PreviousEdit::Kept);
        let mut installed = matches!(previous, PreviousEdit::Replaced);

        let groups = hooks
            .entry(&config.event)
            .or_insert_with(|| serde_json::json!([]))
            .as_array_mut()
            .context("Expected a hook event array")?;
        if !groups.contains(&desired) {
            anyhow::ensure!(
                !hook_exists_in_array(groups, &command),
                "An existing hook for this event has different settings. Review the registration before replacing it: {command}"
            );
            groups.push(desired.clone());
            changed = true;
            installed = true;
        }
        let shared = records
            .values()
            .any(|owned| owned["event"] == config.event && owned["entry"] == desired);
        if let Some(prior) = prior_name.map(str::to_owned) {
            records.remove(&prior);
        }
        if installed || shared {
            records.insert(
                name.to_owned(),
                serde_json::json!({"event": config.event, "entry": desired}),
            );
        }
        Ok(changed)
    })
}

fn update_previous_registration(
    hooks: &mut Map<String, Value>,
    records: &Map<String, Value>,
    prior_name: Option<&str>,
    event: &str,
    desired: &Value,
) -> PreviousEdit {
    let Some(previous) = prior_name.and_then(|prior| records.get(prior)) else {
        return PreviousEdit::Kept;
    };
    let (Some(previous_event), Some(entry)) = (previous["event"].as_str(), previous.get("entry"))
    else {
        return PreviousEdit::Kept;
    };
    if previous_event == event && entry == desired {
        return PreviousEdit::Kept;
    }
    let shared = records.iter().any(|(owner, owned)| {
        Some(owner.as_str()) != prior_name
            && owned["event"] == previous_event
            && owned["entry"] == *entry
    });
    if shared {
        return PreviousEdit::Kept;
    }
    let Some(groups) = hooks.get_mut(previous_event).and_then(Value::as_array_mut) else {
        return PreviousEdit::Kept;
    };
    let Some(index) = groups.iter().position(|group| group == entry) else {
        return PreviousEdit::Kept;
    };
    if previous_event == event && !groups.contains(desired) {
        groups[index] = desired.clone();
        return PreviousEdit::Replaced;
    }
    groups.remove(index);
    if groups.is_empty() {
        hooks.remove(previous_event);
    }
    PreviousEdit::Removed
}

fn renamed_hook_owner<'a>(
    records: &'a Map<String, Value>,
    inventory: Option<&[String]>,
) -> Option<&'a str> {
    let inventory = inventory?;
    // Two unrecognized rows sharing an executable cannot establish a one to one rename.
    if inventory
        .iter()
        .filter(|name| !records.contains_key(name.as_str()))
        .count()
        != 1
    {
        return None;
    }
    let mut absent = records.keys().filter(|owner| !inventory.contains(owner));
    let candidate = absent.next()?;
    absent.next().is_none().then_some(candidate.as_str())
}

pub(crate) fn hook_receipt_is_outdated(
    dest_dir: &Path,
    name: &str,
    config: &HookConfig,
    inventory: Option<&[String]>,
) -> Result<bool> {
    let command = config.hook_command_path(dest_dir);
    let expected = build_hook_entry(config, &command);
    let receipt = hook_receipt_path(dest_dir, &command);
    if hook_publication::pending(&receipt).try_exists()? {
        return Ok(true);
    }
    let receipts = read_settings_file(&receipt)?;
    Ok(receipts
        .as_object()
        .and_then(|records| {
            records.get(name).or_else(|| {
                renamed_hook_owner(records, inventory).and_then(|owner| records.get(owner))
            })
        })
        .is_some_and(|previous| previous["event"] != config.event || previous["entry"] != expected))
}

pub(crate) fn hook_registration_matches(dest_dir: &Path, config: &HookConfig) -> Result<bool> {
    let settings = read_settings_file(&dest_dir.join("settings.json"))?;
    let expected = build_hook_entry(config, &config.hook_command_path(dest_dir));
    let expected = &expected["hooks"][0];
    Ok(settings["hooks"][&config.event]
        .as_array()
        .is_some_and(|groups| {
            groups.iter().any(|group| {
                group["hooks"].as_array().is_some_and(|hooks| {
                    hooks.iter().any(|entry| {
                        entry["command"] == expected["command"]
                            && entry["type"] == expected["type"]
                            && entry.get("timeout") == expected.get("timeout")
                    })
                })
            })
        }))
}

pub(crate) fn unregister_hook_from_settings(dest_dir: &Path, config: &HookConfig) -> Result<()> {
    if !dest_dir.join("settings.json").try_exists()? {
        return Ok(());
    }
    let command = config.hook_command_path(dest_dir);
    edit_hook_records(dest_dir, &command, |settings, records| {
        records.retain(|_, entry| entry["event"] != config.event);
        let fields = settings
            .as_object_mut()
            .context("Expected a settings object")?;
        let Some(hooks) = fields.get_mut("hooks").and_then(Value::as_object_mut) else {
            return Ok(false);
        };
        let Some(event_hooks) = hooks.get_mut(&config.event).and_then(Value::as_array_mut) else {
            return Ok(false);
        };
        let mut changed = false;
        event_hooks.retain_mut(|group| {
            let Some(commands) = group.get_mut("hooks").and_then(Value::as_array_mut) else {
                return true;
            };
            let before = commands.len();
            commands.retain(|hook| hook["type"] != config.hook_type || hook["command"] != command);
            let removed = before != commands.len();
            changed |= removed;
            !removed || !commands.is_empty()
        });
        if changed && event_hooks.is_empty() {
            hooks.remove(&config.event);
            if hooks.is_empty() {
                fields.remove("hooks");
            }
        }
        Ok(changed)
    })
}
