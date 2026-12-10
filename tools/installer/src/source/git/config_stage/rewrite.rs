use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::publish::StagedSharedConfig;
use super::{GIT_PROBE_TIMEOUT_SECS, git_command, git_output};

type Entry = (Vec<u8>, Option<Vec<u8>>);

#[derive(Default)]
pub(super) struct ConfigDocument {
    pub(super) bytes: Vec<u8>,
    substitutions: Vec<(Entry, Option<Entry>)>,
}

impl ConfigDocument {
    fn include(&mut self, key: &[u8], value: &[u8], original: Option<Entry>) -> Result<()> {
        append_config_entry(&mut self.bytes, key, Some(value))?;
        self.substitutions
            .push(((key.to_vec(), Some(value.to_vec())), original));
        Ok(())
    }

    pub(super) fn updated(&self, path: &Path) -> Result<Option<Vec<u8>>> {
        let current = std::fs::read(path)?;
        if current == self.bytes {
            return Ok(None);
        }
        if self.substitutions.is_empty() {
            return Ok(Some(current));
        }
        // Reuse Git's parse order and undo only the includes introduced for staging.
        let records = read_config_file(path, None, "--no-includes")?;
        let mut substitutions = self.substitutions.clone();
        let mut restored = Vec::new();
        for record in records
            .split(|&byte| byte == 0)
            .filter(|record| !record.is_empty())
        {
            let (key, value) = config_parts(record);
            let original = substitutions
                .iter()
                .position(|((candidate, data), _)| candidate == key && data.as_deref() == value);
            if let Some(index) = original {
                if let Some((key, value)) = substitutions.remove(index).1 {
                    append_config_entry(&mut restored, &key, value.as_deref())?;
                }
            } else {
                append_config_entry(&mut restored, key, value)?;
            }
        }
        Ok(Some(restored))
    }
}

fn checkout_path_include(key: &[u8]) -> bool {
    key.strip_prefix(b"includeif.").is_some_and(|condition| {
        condition.starts_with(b"gitdir:")
            || condition.starts_with(b"gitdir/i:")
            || condition.starts_with(b"worktree:")
    })
}

pub(super) struct CheckoutIncludes<'a> {
    pub(super) source: &'a Path,
    pub(super) staged: &'a Path,
    pub(super) directory: &'a Path,
    pub(super) stage_key: Vec<u8>,
    pub(super) active: std::collections::HashSet<PathBuf>,
    pub(super) mirrors: std::collections::HashMap<(PathBuf, PathBuf), PathBuf>,
    pub(super) mirror_writes: Vec<StagedSharedConfig>,
    pub(super) matches: std::collections::HashMap<Vec<u8>, (bool, bool)>,
}

impl CheckoutIncludes<'_> {
    pub(super) fn rewrite(&mut self, file: &Path) -> Result<ConfigDocument> {
        self.rewrite_file(file, false)
    }

    fn rewrite_file(&mut self, file: &Path, inactive: bool) -> Result<ConfigDocument> {
        let entries = match read_config_file(file, None, "--no-includes") {
            Ok(entries) => entries,
            // Keep an unused malformed include inert until Git actually selects it.
            Err(_) if inactive => {
                return Ok(ConfigDocument {
                    bytes: std::fs::read(file)?,
                    ..Default::default()
                });
            }
            Err(error) => return Err(error),
        };
        if !entries
            .split(|&byte| byte == 0)
            .any(|entry| is_config_include(config_parts(entry).0))
        {
            return Ok(ConfigDocument {
                bytes: std::fs::read(file)?,
                ..Default::default()
            });
        }
        self.rewrite_entries(
            file.parent(),
            entries
                .split(|&byte| byte == 0)
                .filter(|record| !record.is_empty()),
        )
    }

    pub(super) fn rewrite_entries<'a>(
        &mut self,
        base: Option<&Path>,
        entries: impl Iterator<Item = &'a [u8]>,
    ) -> Result<ConfigDocument> {
        let mut output = ConfigDocument::default();
        for record in entries {
            let (key, value) = config_parts(record);
            match value {
                Some(value) if is_config_include(key) && !value.is_empty() => {
                    self.rewrite_include(&mut output, base, key, value)?;
                }
                _ => append_config_entry(&mut output.bytes, key, value)?,
            }
        }
        Ok(output)
    }

    fn rewrite_include(
        &mut self,
        output: &mut ConfigDocument,
        base: Option<&Path>,
        key: &[u8],
        value: &[u8],
    ) -> Result<()> {
        let original = (key.to_vec(), Some(value.to_vec()));
        let key = absolute_gitdir_condition(key, base);
        let alias = if !self.stage_key.is_empty() && checkout_path_include(&key) {
            let (source, stage) = self.condition_matches(&key)?;
            anyhow::ensure!(
                source || !stage,
                "The staged checkout matches a different Git path condition"
            );
            source && !stage
        } else {
            false
        };
        // Git expands tilde paths only for an active include. Preserve literals it did not expand.
        match self.include_path(base, value)? {
            Some(path) => {
                let path = self.mirror(&path)?;
                let path = path.as_os_str().as_encoded_bytes();
                output.include(&key, path, Some(original))?;
                if alias {
                    output.include(&self.stage_key, path, None)?;
                }
            }
            None => {
                anyhow::ensure!(
                    !alias,
                    "Cannot resolve a Git include for the staged checkout"
                );
                output.include(&key, value, Some(original))?;
            }
        }
        Ok(())
    }

    fn mirror(&mut self, path: &Path) -> Result<PathBuf> {
        let parent = path
            .parent()
            .context("Git include has no parent directory")?;
        let parent = parent.canonicalize().unwrap_or_else(|_| parent.to_owned());
        let canonical = path.canonicalize().unwrap_or_else(|_| path.to_owned());
        let active = self.active.contains(&canonical);
        let present = match std::fs::metadata(path) {
            Ok(metadata) if metadata.is_file() => true,
            Ok(_) => return Ok(path.to_owned()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
            Err(_) if !active => return Ok(path.to_owned()),
            Err(error) => return Err(error.into()),
        };
        let key = (canonical, parent);
        if let Some(existing) = self.mirrors.get(&key) {
            return Ok(existing.clone());
        }
        let mirror = self
            .directory
            .join(format!("include-{}", self.mirrors.len()));
        self.mirrors.insert(key, mirror.clone());
        let document = if present {
            self.rewrite_file(path, !active)?
        } else {
            ConfigDocument::default()
        };
        self.mirror_writes.push(StagedSharedConfig::new(
            mirror.clone(),
            path.to_owned(),
            document,
        )?);
        Ok(mirror)
    }

    fn include_path(&self, base: Option<&Path>, value: &[u8]) -> Result<Option<PathBuf>> {
        let path = if value.starts_with(b"~") || value.starts_with(b"%(prefix)/") {
            let path_probe = self.directory.join("include-path");
            let mut config = Vec::new();
            append_config_entry(&mut config, b"hibi-checkout.path", Some(value))?;
            std::fs::write(&path_probe, config)?;
            let mut read = git_command(None);
            read.arg("config").arg("--file").arg(path_probe).args([
                "--null",
                "--type=path",
                "--get",
                "hibi-checkout.path",
            ]);
            let Ok(path) = git_output(&mut read, "config", GIT_PROBE_TIMEOUT_SECS, None) else {
                return Ok(None);
            };
            PathBuf::from(std::str::from_utf8(
                path.strip_suffix(b"\0").unwrap_or(&path),
            )?)
        } else {
            PathBuf::from(std::str::from_utf8(value)?)
        };
        if path.is_absolute() {
            Ok(Some(path))
        } else {
            Ok(base.map(|base| base.join(path)))
        }
    }

    fn condition_matches(&mut self, key: &[u8]) -> Result<(bool, bool)> {
        if let Some(&known) = self.matches.get(key) {
            return Ok(known);
        }
        let probe = self.directory.join("include-condition");
        let marker = self.directory.join("include-marker");
        let mut config = Vec::new();
        append_config_entry(
            &mut config,
            key,
            Some(marker.as_os_str().as_encoded_bytes()),
        )?;
        std::fs::write(&probe, config)?;
        let matches = |checkout| -> Result<bool> {
            Ok(read_config_file(&probe, Some(checkout), "--includes")?
                .split(|&byte| byte == 0)
                .any(|entry| entry == b"hibi-checkout.matched\nyes"))
        };
        let result = (matches(self.source)?, matches(self.staged)?);
        self.matches.insert(key.to_vec(), result);
        Ok(result)
    }
}

pub(super) fn config_parts(record: &[u8]) -> (&[u8], Option<&[u8]>) {
    let mut parts = record.splitn(2, |&byte| byte == b'\n');
    (parts.next().unwrap_or_default(), parts.next())
}

pub(super) fn is_config_include(key: &[u8]) -> bool {
    key == b"include.path" || (key.starts_with(b"includeif.") && key.ends_with(b".path"))
}

fn absolute_gitdir_condition(key: &[u8], base: Option<&Path>) -> Vec<u8> {
    for prefix in [
        b"includeif.gitdir:".as_slice(),
        b"includeif.gitdir/i:",
        b"includeif.worktree:",
    ] {
        let Some(pattern) = key.strip_prefix(prefix) else {
            continue;
        };
        let home = crate::paths::home_dir();
        let absolute = pattern
            .strip_prefix(b"./")
            .zip(base)
            .or_else(|| pattern.strip_prefix(b"~/").zip(home.as_deref()));
        if let Some((pattern, base)) = absolute {
            let mut key = prefix.to_vec();
            for &byte in base.as_os_str().as_encoded_bytes() {
                if matches!(byte, b'*' | b'?' | b'[' | b']' | b'\\') {
                    key.push(b'\\');
                }
                key.push(byte);
            }
            key.push(b'/');
            key.extend_from_slice(pattern);
            return key;
        }
    }
    key.to_vec()
}

pub(super) fn read_config_file(
    path: &Path,
    checkout: Option<&Path>,
    includes: &str,
) -> Result<Vec<u8>> {
    let mut cmd = git_command(checkout);
    cmd.arg("config")
        .arg("--file")
        .arg(path)
        .args(["--null", includes, "--list"]);
    git_output(&mut cmd, "config", GIT_PROBE_TIMEOUT_SECS, None)
}

pub(super) fn append_config_entry(
    output: &mut Vec<u8>,
    key: &[u8],
    value: Option<&[u8]>,
) -> Result<()> {
    let first = key
        .iter()
        .position(|&byte| byte == b'.')
        .context("Invalid Git config key")?;
    let last = key.iter().rposition(|&byte| byte == b'.').unwrap_or(first);
    output.push(b'[');
    output.extend_from_slice(&key[..first]);
    if first != last {
        output.push(b' ');
        quote_config_bytes(output, &key[first + 1..last], false);
    }
    output.extend_from_slice(b"]\n\t");
    output.extend_from_slice(&key[last + 1..]);
    if let Some(value) = value {
        output.extend_from_slice(b" = ");
        quote_config_bytes(output, value, true);
    }
    output.push(b'\n');
    Ok(())
}

fn quote_config_bytes(output: &mut Vec<u8>, bytes: &[u8], is_value: bool) {
    output.push(b'"');
    for &byte in bytes {
        match byte {
            b'"' | b'\\' => output.extend_from_slice(&[b'\\', byte]),
            b'\n' if is_value => output.extend_from_slice(b"\\n"),
            b'\t' if is_value => output.extend_from_slice(b"\\t"),
            8 if is_value => output.extend_from_slice(b"\\b"),
            _ => output.push(byte),
        }
    }
    output.push(b'"');
}
