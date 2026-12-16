use std::collections::HashMap;

use super::{App, REVIEW_SYNC_CHANGES, RescanResult};
use crate::component::{Component, InstallStatus};

impl App {
    pub(super) fn apply_source_rescan(
        &mut self,
        mut rescan: RescanResult,
        synced_index: Option<usize>,
    ) -> Option<String> {
        let previous_components = std::mem::take(&mut self.components);
        let mut previous_choices: HashMap<_, Vec<_>> = HashMap::new();
        for item in &previous_components {
            previous_choices
                .entry(item.selection_key())
                .or_default()
                .push(item);
        }
        let select_new = |item: &Component| Some(item.source_index) == synced_index;
        let selection = |item: &Component| {
            previous_choices
                .get(&item.selection_key())
                .map(|previous| restored_component_selection(item, previous, select_new(item)))
        };
        let file_changes = rescan.components.len() != previous_components.len()
            || rescan.components.iter().any(|item| {
                file_needs_review(
                    item,
                    previous_choices
                        .get(&item.selection_key())
                        .map(Vec::as_slice),
                )
            });
        let registration_changes = self.restore_registration_choices(&mut rescan);
        self.components = rescan.components;
        self.mcp_servers = rescan.mcp_servers;
        self.plugins = rescan.plugins;
        for item in &mut self.components {
            if let Some((selected, overridden)) = selection(item) {
                item.selected = selected;
                item.selection_overridden = overridden;
            } else {
                item.selected &= select_new(item);
            }
        }
        let notice = self.content_summary();
        for item in &mut self.components {
            item.selected &= selection(item).map_or(select_new(item), |(selected, _)| selected);
        }
        self.rebuild_tree_views();
        self.reset_visible_list_cursors();
        notice.or_else(|| {
            (synced_index.is_some()
                && (file_changes || registration_changes)
                && self.workspace_update_notice.is_none())
            .then(|| REVIEW_SYNC_CHANGES.to_owned())
        })
    }
    fn restore_registration_choices(&self, rescan: &mut RescanResult) -> bool {
        let previous_servers: HashMap<_, _> = self
            .mcp_servers
            .iter()
            .map(|item| (item.def.name.as_str(), item))
            .collect();
        let mut registration_changes = self.mcp_servers.len() != rescan.mcp_servers.len()
            || self.plugins.len() != rescan.plugins.len();
        for item in &mut rescan.mcp_servers {
            let previous = previous_servers
                .get(item.def.name.as_str())
                .filter(|previous| {
                    previous.source_name == item.source_name
                        && previous.source_root == item.source_root
                        && previous.def == item.def
                });
            registration_changes |= previous.is_none();
            item.selected = previous.is_some_and(|previous| previous.selected);
        }
        let previous_plugins: HashMap<_, _> = self
            .plugins
            .iter()
            .map(|item| (item.def.id(), item))
            .collect();
        for item in &mut rescan.plugins {
            let previous = previous_plugins.get(&item.def.id()).filter(|previous| {
                previous.source_name == item.source_name
                    && previous.source_root == item.source_root
                    && previous.def == item.def
            });
            registration_changes |= previous.is_none();
            item.selected = previous.is_some_and(|previous| previous.selected);
        }
        registration_changes
    }
}

fn restored_component_selection(
    item: &Component,
    previous: &[&Component],
    select_new: bool,
) -> (bool, bool) {
    let same_provider = |choice: &Component| {
        choice.source_name == item.source_name
            && (item.source_name == "bundled" || choice.source_path == item.source_path)
    };
    let default_unchecked = |choice: &Component| {
        !choice.selection_overridden
            && !choice.selected
            && choice.status == InstallStatus::Unchanged
            && matches!(item.status, InstallStatus::Modified)
            && item.selected
    };
    if matches!(item.status, InstallStatus::Blocked(_)) {
        return (
            false,
            previous.iter().any(|choice| choice.selection_overridden),
        );
    }
    if item.hook_config.is_some() {
        if let Some(choice) = previous.iter().find(|choice| choice.name == item.name) {
            return (
                same_provider(choice)
                    && (choice.selected || select_new && default_unchecked(choice)),
                choice.selection_overridden,
            );
        }
        if !select_new {
            return (false, false);
        }
    }
    (
        previous.iter().all(|choice| {
            choice.selected || select_new && same_provider(choice) && default_unchecked(choice)
        }) && previous.iter().any(|choice| same_provider(choice)),
        previous.iter().any(|choice| choice.selection_overridden),
    )
}

fn file_needs_review(item: &Component, previous: Option<&[&Component]>) -> bool {
    if item.status == InstallStatus::Modified && item.is_install_eligible() {
        return true;
    }
    (item.status == InstallStatus::New || item.source_fingerprint.is_some())
        && !previous.is_some_and(|items| {
            items.iter().any(|choice| {
                choice.source_name == item.source_name
                    && choice.source_fingerprint == item.source_fingerprint
                    && choice.hook_definition == item.hook_definition
            })
        })
}
