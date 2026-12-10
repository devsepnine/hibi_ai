use super::validation::is_safe_identifier;
use crate::{
    mcp::{McpServer, McpServerDef, McpStatus},
    plugin::{Plugin, PluginDef, PluginStatus},
    source::{self, ResolvedSource, catalog},
    target::TargetCli,
};
use anyhow::Result;
use std::{collections::HashSet, path::Path};

pub(crate) const RETIRED: &str = "removed from catalog";

fn known(sources: &[ResolvedSource], cli: TargetCli, scope: &str) -> Result<HashSet<String>> {
    let Some(official) = sources.first() else {
        return Ok(HashSet::new());
    };
    let path = &official.path;
    if !path.join(catalog::BASE).is_file()
        && !path
            .parent()
            .is_some_and(|p| p.join(catalog::BASE).is_file())
    {
        return Ok(HashSet::new());
    }
    let bundled = source::find_source_dir()?;
    let mut ids: HashSet<_> = catalog::read(&bundled)?.registrations.into_keys().collect();
    let receipt = catalog::receipts::path(&cli.get_dest_dir()?)?;
    let suffix = format!("/{scope}");
    for key in catalog::receipts::read(&receipt)?.into_keys() {
        if key.starts_with("plugins/") {
            ids.insert(key);
        } else if key.starts_with("mcps/")
            && let Some(id) = key.strip_suffix(&suffix)
        {
            ids.insert(id.to_owned());
        }
    }
    Ok(ids)
}

pub(super) fn servers(
    rows: &mut Vec<McpServer>,
    installed: &[String],
    sources: &[ResolvedSource],
    cli: TargetCli,
    project: Option<&Path>,
) -> Result<()> {
    let missing: Vec<_> = installed
        .iter()
        .filter(|name| is_safe_identifier(name) && !rows.iter().any(|s| &s.def.name == *name))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let known = known(
        sources,
        cli,
        project.and_then(Path::to_str).unwrap_or("user"),
    )?;
    for name in missing {
        if known.contains(&format!("mcps/{name}")) {
            rows.push(McpServer {
                def: McpServerDef {
                    name: name.clone(),
                    description: RETIRED.into(),
                    category: RETIRED.into(),
                    r#type: None,
                    command: None,
                    url: None,
                    env: Vec::new(),
                    setup: None,
                },
                status: McpStatus::Installed,
                selected: false,
                source_name: RETIRED.into(),
                source_root: None,
            });
        }
    }
    Ok(())
}

pub(super) fn plugins(
    rows: &mut Vec<Plugin>,
    installed: &HashSet<String>,
    sources: &[ResolvedSource],
) -> Result<()> {
    let missing: Vec<_> = installed
        .iter()
        .filter(|id| !rows.iter().any(|p| &p.def.id() == *id))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    let known = known(sources, TargetCli::Claude, "user")?;
    for id in missing {
        if let Some((name, market)) = id.split_once('@')
            && is_safe_identifier(name)
            && is_safe_identifier(market)
            && known.contains(&format!("plugins/{id}"))
        {
            rows.push(Plugin {
                def: PluginDef {
                    name: name.into(),
                    marketplace: market.into(),
                    source: String::new(),
                    comment: Some(RETIRED.into()),
                },
                status: PluginStatus::Installed,
                selected: false,
                source_name: RETIRED.into(),
                source_root: None,
            });
        }
    }
    Ok(())
}
