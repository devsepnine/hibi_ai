use std::path::Path;

use anyhow::Result;

use super::App;
use super::types::{Tab, View};
use crate::fs;

fn read_current_settings(dest_dir: &Path) -> (Option<String>, Option<String>) {
    use serde_json::Value;

    let settings_path = dest_dir.join("settings.json");
    if !settings_path.exists() {
        return (None, None);
    }

    let content = match std::fs::read_to_string(&settings_path) {
        Ok(c) => c,
        Err(_) => return (None, None),
    };

    let settings: Value = match serde_json::from_str(&content) {
        Ok(s) => s,
        Err(_) => return (None, None),
    };

    let output_style = settings
        .get("outputStyle")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());

    let statusline = settings
        .get("statusLine")
        .and_then(|v| v.get("command"))
        .and_then(|v| v.as_str())
        .map(|s| s.rsplit(['/', '\\']).next().unwrap_or(s).to_string());

    (output_style, statusline)
}

impl App {
    pub(super) fn refresh_settings_defaults(&mut self) {
        (self.current_output_style, self.current_statusline) =
            read_current_settings(&self.dest_dir);
    }

    fn refresh_setting_rows(&mut self) {
        if fs::installer::refresh_setting_entries(&mut self.components, &self.dest_dir) {
            self.rebuild_component_tree(Tab::Config);
        }
    }

    pub fn set_default_style(&mut self) -> Result<()> {
        // Only works for OutputStyles tab
        if self.tab != Tab::OutputStyles {
            self.status_message = Some("Switch to Styles tab to set default".to_string());
            return Ok(());
        }

        if let Some(idx) = self.selected_component_index() {
            if let Some(component) = self.components.get(idx) {
                // Get style name without extension
                let style_name = component
                    .name
                    .strip_suffix(".md")
                    .unwrap_or(&component.name)
                    .to_string();

                fs::installer::set_output_style(&self.dest_dir, &style_name)?;
                self.refresh_setting_rows();
                self.current_output_style = Some(style_name.clone());
                self.status_message = Some(format!("Set default output style: {}", style_name));
            }
        }
        Ok(())
    }

    pub fn unset_default_style(&mut self) -> Result<()> {
        // Only works for OutputStyles tab
        if self.tab != Tab::OutputStyles {
            self.status_message = Some("Switch to OutputStyles tab to unset default".to_string());
            return Ok(());
        }

        fs::installer::unset_output_style(&self.dest_dir)?;
        self.refresh_setting_rows();
        self.current_output_style = None;
        self.status_message = Some("Unset default output style".to_string());
        Ok(())
    }

    pub fn set_statusline(&mut self) -> Result<()> {
        // Only works for Statusline tab
        if self.tab != Tab::Statusline {
            self.status_message = Some("Switch to Statusline tab to set default".to_string());
            return Ok(());
        }

        if let Some(idx) = self.selected_component_index() {
            if let Some(component) = self.components.get(idx) {
                let name = component.name.clone();
                fs::installer::set_statusline(&self.dest_dir, &name)?;
                self.refresh_setting_rows();
                self.status_message = Some(format!("Set statusline: {name}"));
                self.current_statusline = Some(name);
            }
        }
        Ok(())
    }

    pub fn unset_statusline(&mut self) -> Result<()> {
        // Only works for Statusline tab
        if self.tab != Tab::Statusline {
            self.status_message = Some("Switch to Statusline tab to unset default".to_string());
            return Ok(());
        }

        fs::installer::unset_statusline(&self.dest_dir)?;
        self.refresh_setting_rows();
        self.current_statusline = None;
        self.status_message = Some("Unset statusline".to_string());
        Ok(())
    }

    pub fn show_diff(&mut self) -> Result<()> {
        if self.tab == Tab::McpServers || self.tab == Tab::Plugins {
            return Ok(());
        }

        if let Some(idx) = self.selected_component_index() {
            if let Some(c) = self.components.get(idx) {
                let _guard = if let Some(expected) = c.git_fingerprint() {
                    let verified = (|| -> Result<_> {
                        let paths: Vec<_> = std::iter::once(c.source_path.as_path())
                            .chain(c.hook_definition.iter().map(|(path, _)| path.as_path()))
                            .collect();
                        let guard = crate::source::lock_git_files(&paths)?;
                        fs::verify_source_fingerprint(&c.source_path, expected)?;
                        if let Some((path, expected)) = &c.hook_definition {
                            fs::verify_hook_definition(path, expected)?;
                        }
                        Ok(guard)
                    })();
                    match verified {
                        Ok(guard) => Some(guard),
                        Err(error) => {
                            self.status_message =
                                Some(format!("Cannot show Git preview: {error:#}"));
                            return Ok(());
                        }
                    }
                } else {
                    None
                };
                let diff = if let Some(reason) = c.status.blocking_reason() {
                    reason.to_owned()
                } else if let Some(setting) = &c.setting_entry {
                    fs::installer::preview_setting(c, setting)
                } else {
                    let mut description = fs::diff::compare_files(&c.source_path, &c.dest_path)?;
                    if c.git_fingerprint().is_some()
                        && c.dest_path.is_file()
                        && let Some((before, after)) = fs::executable_mode_change(
                            &c.component_type,
                            &c.source_path,
                            &c.dest_path,
                        )?
                    {
                        description = format!(
                            "Executable permission bits: {before:03o} → {after:03o}\n\n{}",
                            description.replacen(" (identical) ===", " (content unchanged) ===", 1)
                        );
                    }
                    description
                };
                self.diff_content = Some(diff);
                self.diff_scroll = 0;
                self.current_view = View::Diff;
            }
        }
        Ok(())
    }

    pub fn close_diff(&mut self) {
        self.diff_content = None;
        self.current_view = View::List;
    }

    pub fn scroll_diff_down(&mut self) {
        self.diff_scroll = self.diff_scroll.saturating_add(1);
    }

    pub fn scroll_diff_up(&mut self) {
        self.diff_scroll = self.diff_scroll.saturating_sub(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::{Component, ComponentType, InstallStatus, statusline_binary_name};

    #[test]
    fn direct_statusline_changes_refresh_settings_rows() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let mut app = super::super::test_support::fresh_app();
        app.dest_dir = fixture.path().join(".claude");
        std::fs::create_dir(&app.dest_dir)?;
        let binary = statusline_binary_name();
        let template = fixture.path().join("template.json");
        std::fs::write(
            &template,
            b"{\"statusLine\":{\"type\":\"command\",\"command\":\"fixture\"}}",
        )?;
        let file = Component::new(
            ComponentType::ConfigFile,
            "settings.json".into(),
            template,
            app.dest_dir.join("settings.json"),
            InstallStatus::New,
        );
        app.components = fs::installer::scan_setting_entries(&file)?;
        app.components.push(Component::new(
            ComponentType::Statusline,
            binary.into(),
            binary.into(),
            app.dest_dir.join("statusline").join(binary),
            InstallStatus::New,
        ));
        app.tab = Tab::Statusline;
        app.rebuild_tree_views();

        app.set_statusline()?;
        assert_eq!(app.components[0].status, InstallStatus::Modified);
        app.unset_statusline()?;
        assert_eq!(app.components[0].status, InstallStatus::New);
        Ok(())
    }
}
