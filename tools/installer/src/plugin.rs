#[derive(Clone, Debug, PartialEq)]
pub enum PluginStatus {
    Unknown,
    Installed,
    NotInstalled,
}

impl PluginStatus {
    pub fn display(&self) -> &str {
        match self {
            Self::Unknown => "unknown",
            Self::Installed => "installed",
            Self::NotInstalled => "not installed",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PluginDef {
    pub name: String,
    pub marketplace: String, // marketplace name (e.g., "claude-plugins-official")
    pub source: String,      // marketplace source URL
    pub comment: Option<String>,
}

impl PluginDef {
    pub fn id(&self) -> String {
        format!("{}@{}", self.name, self.marketplace)
    }
}

#[derive(Clone, Debug)]
pub struct Plugin {
    pub def: PluginDef,
    pub selected: bool,
    pub status: PluginStatus,
    pub source_name: String,
    pub(crate) source_root: Option<std::path::PathBuf>,
}

impl Plugin {
    pub fn new(def: PluginDef, status: PluginStatus) -> Self {
        Self {
            def,
            selected: false,
            status,
            source_name: "bundled".to_string(),
            source_root: None,
        }
    }

    pub fn short_repo(&self) -> String {
        // https://github.com/anthropics/claude-plugins-official.git -> anthropics/claude-plugins-official
        self.def
            .source
            .trim_end_matches(".git")
            .split("github.com/")
            .last()
            .unwrap_or(&self.def.source)
            .to_string()
    }
}

/// plugins.yaml 파싱 결과
/// 형식: Vec<(marketplace_name, source_url, plugin_name, comment)>
pub type PluginCatalog = Vec<(String, String, String, Option<String>)>;

/// plugins.yaml 파싱 (새 형식과 이전 형식 모두 지원)
/// 새 형식:
/// ```yaml
/// marketplaces:
///   marketplace-name:
///     source: https://github.com/repo.git
///     plugins:
///       - plugin-name # comment
/// ```
/// 이전 형식 (하위 호환성):
/// ```yaml
/// https://github.com/repo.git:
///   - plugin-name # comment
/// ```
pub fn parse_plugins_yaml(content: &str) -> PluginCatalog {
    use serde_yaml_bw::Value;

    let mut catalog = PluginCatalog::new();

    let yaml: Value = match serde_yaml_bw::from_str(content) {
        Ok(v) => v,
        Err(_) => return catalog,
    };

    // 새 형식: marketplaces 섹션 확인
    if let Some(marketplaces) = yaml.get("marketplaces") {
        if let Some(marketplaces_map) = marketplaces.as_mapping() {
            for (marketplace_name, marketplace_data) in marketplaces_map {
                let marketplace_name = marketplace_name.as_str().unwrap_or("").to_string();

                if let Some(data_map) = marketplace_data.as_mapping() {
                    // Use &str indexing (Mapping::Index<&str>) rather than
                    // building a `Value::String(.., None)`: the &str path
                    // routes through HashLikeValue which ignores the anchor
                    // slot, so lookup keeps working even if the parser ever
                    // attaches an anchor to a key. Value's derived PartialEq
                    // would compare the anchor and silently miss.
                    let source = data_map
                        .get("source")
                        .and_then(|s| s.as_str())
                        .unwrap_or("")
                        .to_string();

                    if let Some(plugins) = data_map.get("plugins") {
                        if let Some(plugins_seq) = plugins.as_sequence() {
                            for plugin_entry in plugins_seq {
                                let (name, comment) = parse_plugin_entry(plugin_entry);
                                if !name.is_empty() {
                                    catalog.push((
                                        marketplace_name.clone(),
                                        source.clone(),
                                        name,
                                        comment,
                                    ));
                                }
                            }
                        }
                    }
                }
            }
        }
    } else {
        // 이전 형식: repo URL이 키인 경우 (하위 호환성)
        if let Some(root_map) = yaml.as_mapping() {
            for (key, value) in root_map {
                let key_str = key.as_str().unwrap_or("");

                // repo URL 형식 체크
                if key_str.starts_with("https://") {
                    let repo_url = key_str.to_string();
                    // marketplace 이름은 repo에서 추출
                    let marketplace_name = extract_marketplace_name(&repo_url);

                    if let Some(plugins_seq) = value.as_sequence() {
                        for plugin_entry in plugins_seq {
                            let (name, comment) = parse_plugin_entry(plugin_entry);
                            if !name.is_empty() {
                                catalog.push((
                                    marketplace_name.clone(),
                                    repo_url.clone(),
                                    name,
                                    comment,
                                ));
                            }
                        }
                    }
                }
            }
        }
    }

    catalog
}

fn parse_plugin_entry(entry: &serde_yaml_bw::Value) -> (String, Option<String>) {
    // 객체 형식: { name: "...", description: "..." }
    if let Some(obj) = entry.as_mapping() {
        // &str indexing is the anchor-safe path; see comment in
        // parse_plugins_yaml for why we don't build Value::String keys.
        let name = obj
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let description = obj
            .get("description")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());

        return (name, description);
    }

    // 문자열 형식 (하위 호환성): "plugin-name"
    if let Some(s) = entry.as_str() {
        (s.trim().to_string(), None)
    } else {
        (String::new(), None)
    }
}

fn extract_marketplace_name(repo_url: &str) -> String {
    // https://github.com/anthropics/claude-plugins-official.git -> claude-plugins-official
    repo_url
        .trim_end_matches(".git")
        .split('/')
        .last()
        .unwrap_or("unknown")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_plugins_yaml_new_format() {
        let yaml = r#"
marketplaces:
  claude-plugins-official:
    source: https://github.com/anthropics/claude-plugins-official.git
    plugins:
      - name: rust-analyzer-lsp
        description: Rust 언어 서버 (코드 분석, 자동완성)
      - name: typescript-lsp
        description: TypeScript/JavaScript 언어 서버
  anthropic-agent-skills:
    source: https://github.com/anthropics/skills.git
    plugins:
      - name: document-skills
        description: 문서 생성/편집
"#;

        let catalog = parse_plugins_yaml(yaml);

        assert_eq!(catalog.len(), 3);

        // Find entries
        let rust_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "rust-analyzer-lsp")
            .unwrap();
        assert_eq!(rust_entry.0, "claude-plugins-official");
        assert_eq!(
            rust_entry.1,
            "https://github.com/anthropics/claude-plugins-official.git"
        );
        assert_eq!(
            rust_entry.3,
            Some("Rust 언어 서버 (코드 분석, 자동완성)".to_string())
        );

        let ts_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "typescript-lsp")
            .unwrap();
        assert_eq!(
            ts_entry.3,
            Some("TypeScript/JavaScript 언어 서버".to_string())
        );

        let doc_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "document-skills")
            .unwrap();
        assert_eq!(doc_entry.0, "anthropic-agent-skills");
        assert_eq!(doc_entry.3, Some("문서 생성/편집".to_string()));
    }

    #[test]
    fn test_parse_plugins_yaml_old_format() {
        let yaml = r#"
https://github.com/anthropics/claude-plugins-official.git:
  - rust-analyzer-lsp
  - typescript-lsp
"#;

        let catalog = parse_plugins_yaml(yaml);
        assert_eq!(catalog.len(), 2);

        let rust_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "rust-analyzer-lsp")
            .unwrap();
        assert_eq!(rust_entry.0, "claude-plugins-official"); // extracted from URL
        assert_eq!(rust_entry.3, None); // No description in old format
    }

    #[test]
    fn test_parse_plugins_yaml_mixed_format() {
        // 새 형식 내에서 객체와 문자열 혼용 (하위 호환성)
        let yaml = r#"
marketplaces:
  claude-plugins-official:
    source: https://github.com/anthropics/claude-plugins-official.git
    plugins:
      - name: rust-analyzer-lsp
        description: Rust 언어 서버
      - typescript-lsp
"#;

        let catalog = parse_plugins_yaml(yaml);
        assert_eq!(catalog.len(), 2);

        let rust_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "rust-analyzer-lsp")
            .unwrap();
        assert_eq!(rust_entry.3, Some("Rust 언어 서버".to_string()));

        let ts_entry = catalog
            .iter()
            .find(|(_, _, name, _)| name == "typescript-lsp")
            .unwrap();
        assert_eq!(ts_entry.3, None); // No description for string format
    }

    #[test]
    fn test_plugin_short_repo() {
        let plugin = Plugin::new(
            PluginDef {
                name: "test".to_string(),
                marketplace: "claude-plugins-official".to_string(),
                source: "https://github.com/anthropics/claude-plugins-official.git".to_string(),
                comment: None,
            },
            PluginStatus::NotInstalled,
        );

        assert_eq!(plugin.short_repo(), "anthropics/claude-plugins-official");
    }
}
