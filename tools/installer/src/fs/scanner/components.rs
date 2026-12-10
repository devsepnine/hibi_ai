use crate::source::GitCacheReadLocks;

use anyhow::Result;
use std::path::Path;

use crate::component::{
    Component, ComponentType, HookConfig, InstallStatus, statusline_binary_name,
};
use crate::target::TargetCli;

/// Scan all files in a directory as a single component type (for `map_to` sources).
pub(super) fn scan_flat(
    source_dir: &Path,
    dest_dir: &Path,
    component_type: ComponentType,
    target_cli: TargetCli,
    locks: &mut GitCacheReadLocks,
) -> Result<Vec<Component>> {
    let mut components = Vec::new();
    scan_directory(
        source_dir,
        dest_dir,
        component_type,
        target_cli,
        &mut components,
        locks,
    )?;
    Ok(components)
}

/// Scan all component types from a source directory.
pub(super) fn scan_components(
    source_dir: &Path,
    dest_dir: &Path,
    target_cli: TargetCli,
    locks: &mut GitCacheReadLocks,
) -> Result<Vec<Component>> {
    let mut components = Vec::new();

    for kind in super::tree_types(target_cli) {
        let directory = kind.display_name();
        scan_directory(
            &source_dir.join(directory),
            &dest_dir.join(directory),
            kind.clone(),
            target_cli,
            &mut components,
            locks,
        )?;
    }
    components.extend(scan_special(source_dir, dest_dir, target_cli, locks)?);
    Ok(components)
}

pub(crate) fn scan_special(
    source_dir: &Path,
    dest_dir: &Path,
    target: TargetCli,
    locks: &mut GitCacheReadLocks,
) -> Result<Vec<Component>> {
    let mut rows = Vec::new();
    if target == TargetCli::Claude {
        scan_statusline(source_dir, dest_dir, &mut rows, locks)?;
        scan_hooks(source_dir, dest_dir, &mut rows, locks)?;
    }
    add_config_files(source_dir, dest_dir, target, &mut rows, locks)?;
    Ok(rows)
}

fn scan_directory(
    source_dir: &Path,
    dest_dir: &Path,
    component_type: ComponentType,
    target_cli: TargetCli,
    components: &mut Vec<Component>,
    locks: &mut GitCacheReadLocks,
) -> Result<()> {
    locks.protect_path(source_dir)?;
    if !source_dir.exists() {
        return Ok(());
    }

    for entry in super::component_entries(source_dir, &component_type, target_cli) {
        let path = entry.path();
        if super::is_korean_mirror(&path) || !path.is_file() {
            continue;
        }
        locks.protect_path(path)?;

        let relative = path.strip_prefix(source_dir)?;

        // Security: reject path traversal attempts
        if relative
            .components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            continue;
        }

        let dest_path = dest_dir.join(relative);
        let name = relative.to_string_lossy().to_string();
        let status = determine_status(path, &dest_path, locks)?;

        components.push(Component::new(
            component_type.clone(),
            name,
            path.to_path_buf(),
            dest_path,
            status,
        ));
    }

    Ok(())
}

fn scan_statusline(
    source_dir: &Path,
    dest_dir: &Path,
    components: &mut Vec<Component>,
    locks: &mut GitCacheReadLocks,
) -> Result<()> {
    let statusline_dir = source_dir.join("statusline");
    locks.protect_path(&statusline_dir)?;
    if !statusline_dir.exists() {
        return Ok(());
    }

    let binary_name = statusline_binary_name();

    let binary_path = statusline_dir.join(binary_name);
    locks.protect_path(&binary_path)?;
    if !binary_path.exists() {
        return Ok(());
    }

    let dest_path = dest_dir.join("statusline").join(binary_name);
    let status = determine_status(&binary_path, &dest_path, locks)?;

    components.push(Component::new(
        ComponentType::Statusline,
        binary_name.to_string(),
        binary_path,
        dest_path,
        status,
    ));

    Ok(())
}

fn scan_hooks(
    source_dir: &Path,
    dest_dir: &Path,
    components: &mut Vec<Component>,
    locks: &mut GitCacheReadLocks,
) -> Result<()> {
    let hooks_dir = source_dir.join("hooks");
    locks.protect_path(&hooks_dir)?;
    if !hooks_dir.exists() {
        return Ok(());
    }

    for entry in std::fs::read_dir(&hooks_dir)? {
        let entry = entry?;
        let path = entry.path();

        if crate::fs::is_system_entry(&entry.file_name(), true) || !path.is_dir() {
            continue;
        }
        locks.protect_path(&path)?;

        let hook_yaml = path.join("hook.yaml");
        locks.protect_path(&hook_yaml)?;
        if !hook_yaml.exists() {
            continue;
        }

        let config_content = std::fs::read_to_string(&hook_yaml)?;
        let config: HookConfig = serde_yaml_bw::from_str(&config_content)?;

        let hook_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown");

        let first = components.len();
        scan_hook_entry(hook_name, &path, dest_dir, config, components, locks)?;
        for component in &mut components[first..] {
            component.hook_definition = Some((
                hook_yaml.clone(),
                crate::fs::manifest::content_hash(config_content.as_bytes()),
            ));
        }
    }

    Ok(())
}

/// Process a single hook directory entry (deprecated or normal).
fn scan_hook_entry(
    hook_name: &str,
    hook_dir: &Path,
    dest_dir: &Path,
    config: HookConfig,
    components: &mut Vec<Component>,
    locks: &mut GitCacheReadLocks,
) -> Result<()> {
    let binary_name = config.binary_name();

    if config.is_deprecated() {
        let dest_path = dest_dir.join("hooks").join(&binary_name);
        if !dest_path.exists() {
            return Ok(()); // Not installed, cannot uninstall
        }
        let component = Component::new(
            ComponentType::Hooks,
            hook_name.to_string(),
            dest_path.clone(), // source_path = dest_path (uninstall only)
            dest_path,
            InstallStatus::Unchanged,
        )
        .with_hook_config(config);
        components.push(component);
    } else {
        let binary_path = hook_dir.join(&binary_name);
        locks.protect_path(&binary_path)?;
        if !binary_path.exists() {
            return Ok(());
        }

        let dest_path = dest_dir.join("hooks").join(&binary_name);
        let mut status = determine_status(&binary_path, &dest_path, locks)?;
        if status == InstallStatus::Unchanged
            && super::super::installer::hook_registration_matches(dest_dir, &config)
                .is_ok_and(|matches| !matches)
        {
            status = InstallStatus::Modified;
        }

        let component = Component::new(
            ComponentType::Hooks,
            hook_name.to_string(),
            binary_path,
            dest_path,
            status,
        )
        .with_hook_config(config);
        components.push(component);
    }

    Ok(())
}

fn add_config_files(
    source_dir: &Path,
    dest_dir: &Path,
    target_cli: TargetCli,
    components: &mut Vec<Component>,
    locks: &mut GitCacheReadLocks,
) -> Result<()> {
    let config_files = match target_cli {
        TargetCli::Claude => vec!["settings.json", "CLAUDE.md"],
        TargetCli::Codex => vec!["AGENTS.md"],
    };

    for file in config_files {
        let source_path = source_dir.join(file);
        locks.protect_path(&source_path)?;
        if source_path.exists() {
            let dest_path = dest_dir.join(file);
            let status = if file == "settings.json" && dest_path.exists() {
                InstallStatus::Managed
            } else {
                determine_status(&source_path, &dest_path, locks)?
            };

            let mut component = Component::new(
                ComponentType::ConfigFile,
                file.to_string(),
                source_path,
                dest_path,
                status,
            );
            component.selected &= default_selection_allowed(&component, target_cli);
            components.push(component);
        }
    }

    Ok(())
}

pub(super) fn default_selection_allowed(component: &Component, target: TargetCli) -> bool {
    component.component_type != ComponentType::ConfigFile || target != TargetCli::Claude
}

fn determine_status(
    source: &Path,
    dest: &Path,
    locks: &mut GitCacheReadLocks,
) -> Result<InstallStatus> {
    locks.protect_path(source)?;
    locks.protect_path(dest)?;
    if !dest.exists() {
        return Ok(InstallStatus::New);
    }

    let source_content = std::fs::read(source)?;
    let dest_content = std::fs::read(dest)?;

    // Compare with normalized line endings to ignore CRLF/LF differences
    if crate::fs::normalize_line_endings(&source_content)
        == crate::fs::normalize_line_endings(&dest_content)
    {
        Ok(InstallStatus::Unchanged)
    } else {
        Ok(InstallStatus::Modified)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn unique_test_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("hibi_test_{label}_{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn fresh_statusline_scan_installs_only_the_native_binary() {
        let source = unique_test_dir("native_statusline_source");
        let dest = unique_test_dir("native_statusline_dest");
        std::fs::create_dir_all(source.join("statusline")).unwrap();
        for name in ["statusline_macos", "statusline_linux", "statusline.exe"] {
            std::fs::write(source.join("statusline").join(name), name).unwrap();
        }
        let expected = if cfg!(windows) {
            "statusline.exe"
        } else if cfg!(target_os = "macos") {
            "statusline_macos"
        } else {
            "statusline_linux"
        };
        let mut components = Vec::new();
        scan_statusline(
            &source,
            &dest,
            &mut components,
            &mut GitCacheReadLocks::new().unwrap(),
        )
        .unwrap();
        assert_eq!(components.len(), 1);
        assert_eq!(components[0].name, expected);
        assert_eq!(components[0].status, InstallStatus::New);
        crate::fs::installer::install_component(&components[0], &source, &dest).unwrap();
        assert_eq!(
            std::fs::read_to_string(dest.join("statusline").join(expected)).unwrap(),
            expected
        );
        let settings: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(dest.join("settings.json")).unwrap())
                .unwrap();
        assert_eq!(settings["statusLine"]["type"], "command");
        assert!(
            settings["statusLine"]["command"]
                .as_str()
                .unwrap()
                .ends_with(&format!("/statusline/{expected}"))
        );
        std::fs::remove_dir_all(source).unwrap();
        std::fs::remove_dir_all(dest).unwrap();
    }

    #[test]
    fn scan_directory_skips_workspace_subtree() {
        let src = unique_test_dir("scan_ws_src");
        let dst = unique_test_dir("scan_ws_dst");

        // skill-a: one installable file + workspace artifacts that must be skipped
        std::fs::create_dir_all(src.join("skill-a/workspace/iteration-1")).unwrap();
        std::fs::write(src.join("skill-a/SKILL.md"), "ok").unwrap();
        std::fs::write(src.join("skill-a/workspace/iteration-1/log.txt"), "junk").unwrap();
        std::fs::write(src.join("skill-a/workspace/benchmark.json"), "{}").unwrap();

        let mut out = Vec::new();
        scan_directory(
            &src,
            &dst,
            ComponentType::Skills,
            TargetCli::Claude,
            &mut out,
            &mut GitCacheReadLocks::new().unwrap(),
        )
        .unwrap();

        assert_eq!(out.len(), 1, "only SKILL.md should be scanned");
        assert!(out[0].name.ends_with("SKILL.md"));
        assert!(!out.iter().any(|c| c.name.contains("workspace")));

        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&dst);
    }

    #[test]
    fn scan_directory_skips_ko_suffix_files() {
        let src = unique_test_dir("scan_ko_src");
        let dst = unique_test_dir("scan_ko_dst");

        // English originals (must install) + Korean reference versions (must skip)
        std::fs::create_dir_all(src.join("skill-b")).unwrap();
        std::fs::write(src.join("skill-b/SKILL.md"), "english").unwrap();
        std::fs::write(src.join("skill-b/SKILL-ko.md"), "한국어").unwrap();
        std::fs::write(src.join("skill-b/README.md"), "readme").unwrap();
        std::fs::write(src.join("skill-b/README-ko.md"), "리드미").unwrap();
        // Sanity: hyphenated names that are NOT -ko should still install
        std::fs::write(src.join("skill-b/awesome-ko-thing.md"), "keep").unwrap();

        let mut out = Vec::new();
        scan_directory(
            &src,
            &dst,
            ComponentType::Skills,
            TargetCli::Claude,
            &mut out,
            &mut GitCacheReadLocks::new().unwrap(),
        )
        .unwrap();

        let names: Vec<_> = out.iter().map(|c| c.name.as_str()).collect();
        assert!(names.iter().any(|n| n.ends_with("SKILL.md")));
        assert!(names.iter().any(|n| n.ends_with("README.md")));
        assert!(names.iter().any(|n| n.ends_with("awesome-ko-thing.md")));
        assert!(
            !names.iter().any(|n| n.ends_with("-ko.md")),
            "*-ko.md files must be excluded, got {names:?}"
        );

        let _ = std::fs::remove_dir_all(&src);
        let _ = std::fs::remove_dir_all(&dst);
    }
}
