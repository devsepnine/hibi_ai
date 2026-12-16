use crate::source::GitCacheReadLocks;

mod components;
pub(crate) use components::scan_special;
mod external;
mod mcp;
mod plugin;
mod retired;
mod validation;
pub(crate) use retired::RETIRED;

use anyhow::Result;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;
use std::path::Path;

use crate::component::{Component, ComponentType, SourceFingerprint};
use crate::mcp::McpServer;
use crate::plugin::Plugin;
use crate::source::{ResolvedSource, SourceKind};
use crate::target::TargetCli;

fn tree_types(target: TargetCli) -> &'static [ComponentType] {
    match target {
        TargetCli::Claude => ComponentType::TREE_MIRRORED,
        TargetCli::Codex => &[ComponentType::Skills],
    }
}

fn component_entries(
    root: &Path,
    kind: &ComponentType,
    target: TargetCli,
) -> impl Iterator<Item = walkdir::DirEntry> {
    let codex_skills = target == TargetCli::Codex && *kind == ComponentType::Skills;
    walkdir::WalkDir::new(root)
        .min_depth(1)
        .into_iter()
        .filter_entry(move |entry| {
            let name = entry.file_name();
            let is_dir = entry.file_type().is_dir();
            let codex_system_skills =
                codex_skills && entry.depth() == 1 && is_dir && name == ".system";
            !(super::is_system_entry(name, is_dir)
                || (is_dir && name == "workspace")
                || codex_system_skills
                || is_apple_double(entry))
        })
        .filter_map(Result::ok)
}

fn is_apple_double(entry: &walkdir::DirEntry) -> bool {
    use std::io::Read;

    if !entry.file_type().is_file() || !entry.file_name().as_encoded_bytes().starts_with(b"._") {
        return false;
    }
    // RFC 1740 distinguishes AppleDouble metadata from ordinary user files with the same prefix.
    let mut magic = [0; 4];
    std::fs::File::open(entry.path())
        .and_then(|mut file| file.read_exact(&mut magic))
        .is_ok()
        && magic == 0x0005_1607_u32.to_be_bytes()
}

/// Merge items from multiple sources using a last-wins strategy.
///
/// For each source, `scan_fn` produces a list of items. Items with the same
/// key (produced by `key_fn`) are replaced by later sources. Each item gets
/// its source metadata set via `set_source`.
fn merge_scanned<T, K>(
    sources: &[ResolvedSource],
    mut scan_fn: impl FnMut(&ResolvedSource) -> Result<Vec<T>>,
    key_fn: impl Fn(&T) -> K,
    mut set_source: impl FnMut(&mut T, &ResolvedSource, usize),
) -> Result<Vec<T>>
where
    K: Eq + Hash,
{
    let mut seen: HashMap<K, usize> = HashMap::new();
    let mut merged: Vec<T> = Vec::new();

    for (index, source) in sources.iter().enumerate() {
        let items = scan_fn(source)?;
        for mut item in items {
            let key = key_fn(&item);
            set_source(&mut item, source, index);

            if let Some(&idx) = seen.get(&key) {
                merged[idx] = item;
            } else {
                seen.insert(key, merged.len());
                merged.push(item);
            }
        }
    }

    Ok(merged)
}

/// A `*-ko` sibling is the Korean mirror kept for developer readability and is
/// never installed; the English original is what the model reads.
fn is_korean_mirror(path: &Path) -> bool {
    path.file_stem()
        .and_then(|s| s.to_str())
        .is_some_and(|stem| stem.ends_with("-ko"))
}

/// Parse a `map_to` string into a ComponentType.
fn parse_map_to(map_to: &str) -> Option<ComponentType> {
    match map_to.to_lowercase().as_str() {
        "agents" => Some(ComponentType::Agents),
        "commands" => Some(ComponentType::Commands),
        "contexts" => Some(ComponentType::Contexts),
        "rules" => Some(ComponentType::Rules),
        "skills" => Some(ComponentType::Skills),
        "hooks" => Some(ComponentType::Hooks),
        "output-styles" | "styles" => Some(ComponentType::OutputStyles),
        _ => None,
    }
}

/// Scan components from all sources. Later sources override earlier ones.
/// Sources with `map_to` get flat-scanned as a single component type.
///
/// After merging source-based components, this also scans `dest_dir` for
/// files that no source produces and reports them with
/// `InstallStatus::External` so users can see (and optionally remove)
/// orphaned or user-added files. Format scope per type is decided by the
/// scanner (markdown-only for most, all files for Skills).
pub fn scan_all_sources(
    sources: &[ResolvedSource],
    dest_dir: &Path,
    target_cli: TargetCli,
    locks: &mut GitCacheReadLocks,
) -> Result<Vec<Component>> {
    let mut merged = merge_scanned(
        sources,
        |source| {
            if let Some(map_to) = source.map_to.as_deref() {
                if let Some(comp_type) = parse_map_to(map_to) {
                    let type_dir = comp_type.display_name().to_lowercase();
                    let dest = dest_dir.join(&type_dir);
                    components::scan_flat(&source.path, &dest, comp_type, target_cli, locks)
                } else {
                    Ok(Vec::new()) // Unknown map_to value, skip silently
                }
            } else {
                components::scan_components(&source.path, dest_dir, target_cli, locks)
            }
        },
        |c| {
            format!(
                "{}/{}",
                c.component_type.display_name(),
                c.name.replace('\\', "/")
            )
        },
        |c, source, index| {
            c.source_index = index;
            apply_source_metadata(c, source, target_cli)
        },
    )?;

    refresh_hook_inventory(&mut merged, dest_dir);

    if let Some(index) = merged.iter().position(|item| {
        item.is_settings_file()
            && !matches!(item.status, crate::component::InstallStatus::Blocked(_))
    }) {
        let file = &mut merged[index];
        match super::installer::scan_setting_entries(file) {
            Ok(entries) => {
                merged.splice(index..=index, entries);
            }
            Err(error) => {
                file.status = crate::component::InstallStatus::Blocked(format!("{error:#}"));
            }
        }
    }

    // Reuse the same key shape as scan_directory uses for component name
    // (relative path with forward slashes).
    let existing_keys: HashSet<(ComponentType, String)> = merged
        .iter()
        .map(|c| (c.component_type.clone(), c.name.replace('\\', "/")))
        .collect();

    let externals = external::scan_externals(dest_dir, target_cli, &existing_keys)?;
    merged.extend(externals);

    Ok(merged)
}

fn apply_source_metadata(c: &mut Component, source: &ResolvedSource, target_cli: TargetCli) {
    c.source_name.clone_from(&source.label);
    if source.kind == SourceKind::Git && c.is_install_eligible() {
        if matches!(c.status, crate::component::InstallStatus::Unchanged)
            && super::executable_mode_change(&c.component_type, &c.source_path, &c.dest_path)
                .is_ok_and(|change| change.is_some())
        {
            c.status = crate::component::InstallStatus::Modified;
            c.selected = components::default_selection_allowed(c, target_cli);
        }
        match super::source_fingerprint(&c.source_path) {
            Ok(fingerprint) => c.source_fingerprint = Some(SourceFingerprint::Git(fingerprint)),
            Err(error) => {
                c.selected = false;
                c.status = crate::component::InstallStatus::Blocked(format!("{error:#}"));
            }
        }
    } else if source.kind == SourceKind::Local && c.is_install_eligible() {
        c.source_fingerprint = super::source_fingerprint(&c.source_path)
            .ok()
            .map(SourceFingerprint::Local);
    }
}

fn refresh_hook_inventory(components: &mut [Component], dest_dir: &Path) {
    let mut hook_names: HashMap<_, Vec<_>> = HashMap::new();
    for hook in components
        .iter()
        .filter(|component| component.hook_config.is_some())
    {
        hook_names
            .entry(hook.dest_path.clone())
            .or_default()
            .push(hook.name.clone());
    }
    for hook in components
        .iter_mut()
        .filter(|component| component.hook_config.is_some())
    {
        hook.hook_inventory = hook_names.get(&hook.dest_path).cloned();
        if let Some(config) = hook.hook_config.as_ref()
            && !config.is_deprecated()
            && hook.status == crate::component::InstallStatus::Unchanged
            && super::installer::hook_receipt_is_outdated(
                dest_dir,
                &hook.name,
                config,
                hook.hook_inventory.as_deref(),
            )
            .unwrap_or(false)
        {
            hook.status = crate::component::InstallStatus::Modified;
            hook.selected = true;
        }
    }
}

/// Scan MCP servers from all sources. Later sources override earlier ones.
/// Read client registrations once, then reuse the result for each source.
pub fn scan_all_mcp_sources(
    sources: &[ResolvedSource],
    target_cli: TargetCli,
    project: Option<&Path>,
    locks: &mut GitCacheReadLocks,
) -> Result<(Vec<McpServer>, Option<String>)> {
    let registrations = match target_cli {
        TargetCli::Claude => mcp::installed_claude_names(project),
        TargetCli::Codex => crate::fs::codex_mcp_names(),
    };
    let warning = registrations
        .as_ref()
        .err()
        .map(|error| format!("{} MCP scan failed: {error}", target_cli.display_name()));

    let mut servers = merge_scanned(
        sources,
        |source| mcp::scan_with_installed(&source.path, registrations.as_deref().ok(), locks),
        |s| s.def.name.clone(),
        |s, source, _| {
            s.source_name.clone_from(&source.label);
            s.source_root = (source.kind != SourceKind::Bundled).then(|| source.path.clone());
        },
    )?;

    if let Ok(names) = registrations {
        retired::servers(&mut servers, &names, sources, target_cli, project)?;
    }
    Ok((servers, warning))
}

/// Scan plugins from all sources. Later sources override earlier ones.
pub fn scan_all_plugin_sources(
    sources: &[ResolvedSource],
    locks: &mut GitCacheReadLocks,
) -> Result<Vec<Plugin>> {
    let installed = plugin::get_installed_plugins();
    let mut plugins = merge_scanned(
        sources,
        |source| plugin::scan_plugins(&source.path, installed.as_ref(), locks),
        |p| p.def.id(),
        |p, source, _| {
            p.source_name.clone_from(&source.label);
            p.source_root = (source.kind != SourceKind::Bundled).then(|| source.path.clone());
        },
    )?;
    if let Some(names) = installed {
        retired::plugins(&mut plugins, &names, sources)?;
    }
    Ok(plugins)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::component::InstallStatus;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[cfg(unix)]
    #[test]
    fn inventory_does_not_read_unused_or_git_internal_directories() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join("dest");
        std::fs::create_dir_all(source.join("agents"))?;
        std::fs::write(source.join("agents/visible.md"), "visible")?;
        for name in ["unused", ".git"] {
            let path = source.join(name);
            std::fs::create_dir(&path)?;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000))?;
        }
        let rows = scan_all_sources(
            &[ResolvedSource::bundled(&source)],
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new()?,
        );
        for name in ["unused", ".git"] {
            std::fs::set_permissions(source.join(name), std::fs::Permissions::from_mode(0o755))?;
        }
        let rows = rows?;
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].name, "visible.md");
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn git_mode_changes_preserve_target_config_selection_policy() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join("dest");
        std::fs::create_dir_all(&source)?;
        std::fs::create_dir_all(&dest)?;
        for name in ["CLAUDE.md", "AGENTS.md"] {
            for (root, mode) in [(&source, 0o755), (&dest, 0o644)] {
                let path = root.join(name);
                std::fs::write(&path, "same contents")?;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
            }
        }
        for (target, name, selected) in [
            (TargetCli::Claude, "CLAUDE.md", false),
            (TargetCli::Codex, "AGENTS.md", true),
        ] {
            let mut git = ResolvedSource::bundled(&source);
            git.kind = SourceKind::Git;
            let rows = scan_all_sources(
                &[git],
                &dest,
                target,
                &mut GitCacheReadLocks::new().unwrap(),
            )?;
            let row = rows.iter().find(|row| row.name == name).unwrap();
            assert_eq!(row.status, InstallStatus::Modified);
            assert_eq!(row.selected, selected, "{name}");
        }
        Ok(())
    }

    #[cfg(unix)]
    #[test]
    fn git_inventory_compares_executable_bits_after_install_mode_rules() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join("dest");
        for root in [&source, &dest] {
            std::fs::create_dir_all(root.join("agents"))?;
        }
        for (name, source_mode, dest_mode) in
            [("script.md", 0o755, 0o644), ("script.sh", 0o644, 0o755)]
        {
            for (root, mode) in [(&source, source_mode), (&dest, dest_mode)] {
                let path = root.join("agents").join(name);
                std::fs::write(&path, "same contents")?;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
            }
        }
        let rows = scan_all_sources(
            &[ResolvedSource {
                label: "fixture".into(),
                kind: SourceKind::Git,
                path: source,
                is_stale: false,
                branch: None,
                map_to: None,
            }],
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )?;
        let changed = rows.iter().find(|item| item.name == "script.md").unwrap();
        assert_eq!(changed.status, InstallStatus::Modified);
        assert!(changed.selected);
        let normalized = rows.iter().find(|item| item.name == "script.sh").unwrap();
        assert_eq!(normalized.status, InstallStatus::Unchanged);
        assert!(!normalized.selected);
        Ok(())
    }

    #[test]
    fn system_metadata_is_pruned_from_sources_and_external_components() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join(".codex");
        for root in [&source, &dest] {
            for name in [
                ".system/internal/SKILL.md",
                "synced/copy/SKILL.md",
                ".trash/old/SKILL.md",
                "demo/examples/synced/sample.md",
                "demo/__MACOSX/copy.md",
                "demo/.Spotlight-V100/index",
                "demo/.DS_store",
                "demo/._notes.md",
                "demo/Desktop.ini",
                "demo/Thumbs.db",
            ] {
                let path = root.join("skills").join(name);
                std::fs::create_dir_all(path.parent().unwrap())?;
                std::fs::write(path, "metadata")?;
            }
            std::fs::write(root.join("skills/demo/._SKILL.md"), [0, 5, 0x16, 7])?;
        }
        std::fs::write(source.join("skills/demo/SKILL.md"), "skill")?;
        std::fs::write(source.join("skills/demo/.gitignore"), "build/")?;
        std::fs::create_dir_all(dest.join("skills/.system-other"))?;
        std::fs::write(dest.join("skills/.system-other/custom.md"), "keep")?;

        let mut flat = ResolvedSource::bundled(&source.join("skills"));
        flat.map_to = Some("skills".into());
        for source in [ResolvedSource::bundled(&source), flat] {
            for target in [TargetCli::Claude, TargetCli::Codex] {
                let rows = scan_all_sources(
                    std::slice::from_ref(&source),
                    &dest,
                    target,
                    &mut GitCacheReadLocks::new().unwrap(),
                )?;
                let mut names: Vec<_> =
                    rows.iter().map(|row| row.name.replace('\\', "/")).collect();
                names.sort();
                let mut expected = vec![
                    ".system-other/custom.md",
                    "demo/.gitignore",
                    "demo/._notes.md",
                    "demo/SKILL.md",
                    "demo/examples/synced/sample.md",
                    "synced/copy/SKILL.md",
                    ".trash/old/SKILL.md",
                ];
                if target == TargetCli::Claude {
                    expected.push(".system/internal/SKILL.md");
                }
                expected.sort();
                assert_eq!(names, expected);
            }
        }
        Ok(())
    }

    #[test]
    fn settings_rows_install_and_remove_only_selected_keys() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join(".claude");
        std::fs::create_dir(&source)?;
        std::fs::create_dir(&dest)?;
        std::fs::write(
            source.join("settings.json"),
            br#"{"env":{"MCP_TIMEOUT":10000,"KEEP":true},"autoUpdates":false}"#,
        )?;
        let target = dest.join("settings.json");
        std::fs::write(source.join("CLAUDE.md"), b"# Bundled instructions")?;
        std::fs::write(dest.join("CLAUDE.md"), b"# User instructions")?;
        std::fs::write(
            &target,
            br#"{"model":"custom","env":{"USER_VAR":"preserve","MCP_TIMEOUT":5000}}"#,
        )?;
        let sources = [ResolvedSource::bundled(&source)];
        let rows = scan_all_sources(
            &sources,
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )?;
        assert_eq!(
            rows.iter().map(|row| row.name.as_str()).collect::<Vec<_>>(),
            [
                "settings.json/autoUpdates",
                "settings.json/env.KEEP",
                "settings.json/env.MCP_TIMEOUT",
                "CLAUDE.md"
            ]
        );
        assert!(rows.iter().all(|row| !row.selected));
        let timeout = &rows[2];
        assert_eq!(timeout.status, InstallStatus::Modified);
        assert!(!timeout.is_remove_eligible());
        crate::fs::installer::install_component(timeout, &source, &dest)?;
        let read = || {
            serde_json::from_slice::<serde_json::Value>(&std::fs::read(&target).unwrap()).unwrap()
        };
        assert_eq!(
            read(),
            serde_json::json!({"model": "custom", "env": {"USER_VAR": "preserve", "MCP_TIMEOUT": 10000}})
        );

        let rows = scan_all_sources(
            &sources,
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )?;
        assert_eq!(rows[2].status, InstallStatus::Unchanged);
        assert!(rows[2].is_remove_eligible());
        crate::fs::installer::remove_component(&rows[2], &dest)?;
        assert_eq!(
            read(),
            serde_json::json!({"model": "custom", "env": {"USER_VAR": "preserve"}})
        );
        Ok(())
    }

    #[test]
    fn settings_rows_keep_a_value_edited_since_scan() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let source = fixture.path().join("source");
        let dest = fixture.path().join(".claude");
        std::fs::create_dir(&source)?;
        std::fs::create_dir(&dest)?;
        let target = dest.join("settings.json");
        std::fs::write(
            source.join("settings.json"),
            br#"{"env":{"MCP_TIMEOUT":10000}}"#,
        )?;
        std::fs::write(&target, br#"{"env":{"MCP_TIMEOUT":10000}}"#)?;
        let sources = [ResolvedSource::bundled(&source)];
        let rows = scan_all_sources(
            &sources,
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )?;
        let timeout = &rows[0];
        assert_eq!(timeout.name, "settings.json/env.MCP_TIMEOUT");
        let edited = br#"{"env":{"MCP_TIMEOUT":8000,"USER_VAR":true}}"#;
        std::fs::write(&target, edited)?;
        let remove = crate::fs::installer::remove_component(timeout, &dest).unwrap_err();
        assert!(format!("{remove:#}").contains("changed"));
        let install = crate::fs::installer::install_component(timeout, &source, &dest).unwrap_err();
        assert!(format!("{install:#}").contains("changed"));
        assert_eq!(std::fs::read(target)?, edited);
        Ok(())
    }

    #[test]
    fn only_a_ko_suffixed_stem_is_a_korean_mirror() {
        assert!(is_korean_mirror(Path::new("skills/why/SKILL-ko.md")));
        assert!(is_korean_mirror(Path::new("agents/architect-ko.md")));
        assert!(!is_korean_mirror(Path::new("skills/why/SKILL.md")));
        assert!(!is_korean_mirror(Path::new("skills/kotlin/SKILL.md")));
        assert!(!is_korean_mirror(Path::new("skills/why/ko-notes.md")));
    }

    fn unique_dir(label: &str) -> std::path::PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("hibi_scan_all_{label}_{nanos}"));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn merges_source_components_with_external_dest_files() {
        // Layout:
        //   source/agents/keep.md       -> matches dest -> Unchanged
        //   source/agents/managed.md    -> differs from dest -> Modified
        //   dest/agents/keep.md         (matches source content)
        //   dest/agents/managed.md      (different content)
        //   dest/agents/orphan.md       (only in dest -> External)
        //   dest/skills/my-tool/SKILL.md   (only in dest -> External)
        //   dest/skills/my-tool/data.json  (only in dest, Skills companion -> External)
        let source = unique_dir("source");
        let dest = unique_dir("dest");

        std::fs::create_dir_all(source.join("agents")).unwrap();
        std::fs::write(source.join("agents/keep.md"), "shared\n").unwrap();
        std::fs::write(source.join("agents/managed.md"), "v1\n").unwrap();

        std::fs::create_dir_all(dest.join("agents")).unwrap();
        std::fs::create_dir_all(dest.join("skills/my-tool")).unwrap();
        std::fs::write(dest.join("agents/keep.md"), "shared\n").unwrap();
        std::fs::write(dest.join("agents/managed.md"), "v2\n").unwrap();
        std::fs::write(dest.join("agents/orphan.md"), "user-added\n").unwrap();
        std::fs::write(dest.join("skills/my-tool/SKILL.md"), "ext skill\n").unwrap();
        std::fs::write(dest.join("skills/my-tool/data.json"), "{}").unwrap();

        let sources = vec![ResolvedSource::bundled(&source)];
        let components = scan_all_sources(
            &sources,
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )
        .unwrap();

        // Index by (type, name) for assertion.
        let by_key = |t: ComponentType, n: &str| -> Option<&Component> {
            components
                .iter()
                .find(|c| c.component_type == t && c.name.replace('\\', "/") == n)
        };

        // Source-backed components keep their existing statuses.
        let keep = by_key(ComponentType::Agents, "keep.md").expect("keep.md missing");
        assert_eq!(keep.status, InstallStatus::Unchanged);
        assert_eq!(keep.source_name, "bundled");

        let managed = by_key(ComponentType::Agents, "managed.md").expect("managed.md missing");
        assert_eq!(managed.status, InstallStatus::Modified);
        assert_eq!(managed.source_name, "bundled");

        // External-only files surface with External status + external label.
        let orphan = by_key(ComponentType::Agents, "orphan.md").expect("orphan.md missing");
        assert_eq!(orphan.status, InstallStatus::External);
        assert_eq!(orphan.source_name, "external");
        assert!(!orphan.selected, "External must default unselected");

        let skill_md = by_key(ComponentType::Skills, "my-tool/SKILL.md").expect("SKILL.md missing");
        assert_eq!(skill_md.status, InstallStatus::External);

        // Skills companion non-md file surfaces as External (not filtered).
        let companion = by_key(ComponentType::Skills, "my-tool/data.json")
            .expect("data.json must surface as External companion");
        assert_eq!(companion.status, InstallStatus::External);

        // Source-backed components must precede externals (UI ordering
        // contract: known-managed first, user-discoverable last).
        let first_external_idx = components
            .iter()
            .position(|c| c.status == InstallStatus::External)
            .unwrap();
        let last_source_idx = components
            .iter()
            .rposition(|c| c.source_name == "bundled")
            .unwrap();
        assert!(
            last_source_idx < first_external_idx,
            "source-backed components must precede externals"
        );

        let _ = std::fs::remove_dir_all(&source);
        let _ = std::fs::remove_dir_all(&dest);
    }

    #[test]
    fn source_claim_prevents_external_double_count() {
        // A file that exists in both source and dest must appear ONCE
        // (with source status), never as External as well -- otherwise the
        // user would see two list entries for the same file.
        let source = unique_dir("dup_source");
        let dest = unique_dir("dup_dest");

        std::fs::create_dir_all(source.join("commands")).unwrap();
        std::fs::create_dir_all(dest.join("commands")).unwrap();
        std::fs::write(source.join("commands/hello.md"), "v1").unwrap();
        std::fs::write(dest.join("commands/hello.md"), "v1").unwrap();

        let sources = vec![ResolvedSource::bundled(&source)];
        let components = scan_all_sources(
            &sources,
            &dest,
            TargetCli::Claude,
            &mut GitCacheReadLocks::new().unwrap(),
        )
        .unwrap();

        let hellos: Vec<_> = components
            .iter()
            .filter(|c| c.component_type == ComponentType::Commands && c.name == "hello.md")
            .collect();
        assert_eq!(hellos.len(), 1, "hello.md must appear exactly once");
        assert_ne!(
            hellos[0].status,
            InstallStatus::External,
            "source-claimed file must not be External"
        );

        let _ = std::fs::remove_dir_all(&source);
        let _ = std::fs::remove_dir_all(&dest);
    }
}
