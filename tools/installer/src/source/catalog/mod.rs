//! A verified content snapshot replaces the embedded source for inventory scans.
pub(crate) mod receipts;
mod tree;
use crate::distribution::{PUBLIC_KEY, REPO, archive, fetch};
use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    time::Duration,
};
use tree::{copy_verified, verify_tree};

pub(crate) const BASE: &str = "catalog-base.json";
const LIMIT: u64 = 8 << 20;

#[derive(Deserialize)]
pub(crate) struct Catalog {
    schema: u32,
    pub generation: u64,
    pub commit: String,
    minimum_installer: String,
    content_sha256: String,
    pub registrations: BTreeMap<String, String>,
    pub items: BTreeMap<String, Item>,
}

#[derive(Deserialize)]
pub(crate) struct Item {
    archive_sha256: String,
    pub sha256: String,
    pub targets: Vec<String>,
    pub files: BTreeMap<String, FileDigest>,
}

#[derive(Deserialize)]
pub(crate) struct FileDigest {
    pub sha256: String,
    pub mode: u32,
}

#[derive(Serialize, Deserialize)]
struct Signed {
    manifest: String,
    signature: String,
}

impl Signed {
    fn verify(&self, key: &str) -> Result<Catalog> {
        let key = minisign_verify::PublicKey::decode(key)?;
        let sig = minisign_verify::Signature::decode(&self.signature)?;
        key.verify(self.manifest.as_bytes(), &sig, false)
            .context("Invalid official content signature")?;
        let catalog: Catalog = serde_json::from_str(&self.manifest)?;
        ensure!(
            catalog.schema == 1,
            "Update the installer to read this catalog"
        );
        ensure!(
            Version::parse(env!("CARGO_PKG_VERSION"))?
                >= Version::parse(&catalog.minimum_installer)?,
            "Update the installer to v{} or later to receive this content",
            catalog.minimum_installer
        );
        ensure!(
            catalog.content_sha256.len() == 64
                && catalog
                    .content_sha256
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit()),
            "Invalid archive digest"
        );
        Ok(catalog)
    }
}

pub(crate) fn read(base: &Path) -> Result<Catalog> {
    let path = base.join(BASE);
    let mut locks = super::GitCacheReadLocks::new()?;
    locks.protect_path(&path)?;
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

pub(crate) fn active_catalog(bundled: &Path, root: &Path) -> Result<Catalog> {
    read(if root == bundled {
        bundled
    } else {
        root.parent().context("Missing snapshot directory")?
    })
}

pub(crate) fn check_available(bundled: &Path, warnings: &mut Vec<String>) -> Result<bool> {
    if !bundled.join(BASE).try_exists()? {
        return Ok(false);
    }
    let root = resolve(bundled, true, false, None, warnings)?;
    Ok(pending(&active_catalog(bundled, &root)?)?.is_some())
}

fn is_digest(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())
}

fn current(cache: &Path, baseline: &Catalog, key: &str) -> Result<Option<(Catalog, PathBuf)>> {
    let file = cache.join("active.json");
    if !file.try_exists()? {
        return Ok(None);
    }
    let signed: Signed = serde_json::from_slice(&fs::read(file)?)?;
    let catalog = signed.verify(key)?;
    if catalog.generation <= baseline.generation {
        return Ok(None);
    }
    let root = cache
        .join(format!("{}-{}", catalog.generation, catalog.content_sha256))
        .join("src");
    verify_tree(&root, &catalog)?;
    ensure!(
        fs::read_to_string(root.parent().unwrap().join(BASE))? == signed.manifest,
        "Invalid cached catalog index"
    );
    Ok(Some((catalog, root)))
}

fn save_signed(path: &Path, signed: &Signed) -> Result<()> {
    let mut out = tempfile::NamedTempFile::new_in(path.parent().context("Missing catalog cache")?)?;
    serde_json::to_writer(&mut out, signed)?;
    out.flush()?;
    out.as_file().sync_all()?;
    out.persist(path)?;
    Ok(())
}

fn signed_index(path: &Path, key: &str) -> Result<Option<Catalog>> {
    if !path.try_exists()? {
        return Ok(None);
    }
    let signed: Signed = serde_json::from_slice(&fs::read(path)?)?;
    Ok(Some(signed.verify(key)?))
}

fn pending_at(cache: &Path, active: &Catalog, key: &str) -> Result<Option<Catalog>> {
    Ok(
        signed_index(&cache.join("pending.json"), key)?.filter(|candidate| {
            candidate.generation > active.generation
                && candidate.content_sha256 != active.content_sha256
        }),
    )
}

pub(crate) fn pending(active: &Catalog) -> Result<Option<Catalog>> {
    pending_at(
        &crate::paths::require_home_dir()?.join(".hibi/cache/official-content"),
        active,
        PUBLIC_KEY,
    )
}

fn refresh(
    cache: &Path,
    baseline: &Catalog,
    previous: Option<&Catalog>,
    seed: &Path,
    key: &str,
    activate: bool,
    mut download: impl FnMut(&str, u64) -> Result<Vec<u8>>,
) -> Result<Option<PathBuf>> {
    let signed = Signed {
        manifest: String::from_utf8(download("catalog.json", LIMIT)?)?,
        signature: String::from_utf8(download("catalog.json.minisig", 8192)?)?,
    };
    let catalog = signed.verify(key)?;
    if catalog.generation <= previous.unwrap_or(baseline).generation {
        return Ok(None);
    }
    let active = previous.unwrap_or(baseline);
    for name in ["pending.json", "active.json"] {
        // Only authenticated metadata can establish a high water mark. A fresh
        // signed download can also repair a damaged local index.
        if let Ok(Some(known)) = signed_index(&cache.join(name), key) {
            ensure!(
                catalog.generation >= known.generation,
                "Received an older official catalog"
            );
            ensure!(
                catalog.generation != known.generation || catalog.commit == known.commit,
                "Conflicting official catalogs for the same generation"
            );
        }
    }
    if catalog.content_sha256 == active.content_sha256 {
        // A later main commit can deliberately restore the currently installed tree.
        save_signed(&cache.join("pending.json"), &signed)?;
        return Ok(None);
    }
    save_signed(&cache.join("pending.json"), &signed)?;
    if !activate {
        return Ok(None);
    }
    let snapshot = cache.join(format!("{}-{}", catalog.generation, catalog.content_sha256));
    let valid = snapshot.try_exists()?
        && fs::read_to_string(snapshot.join(BASE)).ok().as_deref()
            == Some(signed.manifest.as_str())
        && verify_tree(&snapshot.join("src"), &catalog).is_ok();
    if !valid {
        let staging = tempfile::tempdir_in(cache)?;
        let src = staging.path().join("src");
        fs::create_dir(&src)?;
        for (id, item) in &catalog.items {
            if active
                .items
                .get(id)
                .is_some_and(|before| before.sha256 == item.sha256)
                && copy_verified(seed, &src, item)?
            {
                continue;
            }
            ensure!(
                is_digest(&item.archive_sha256),
                "Invalid item archive digest"
            );
            let bytes = download(&format!("items/{}.tar.gz", item.archive_sha256), 64 << 20)?;
            ensure!(
                format!("{:x}", Sha256::digest(&bytes)) == item.archive_sha256,
                "Official content archive checksum mismatch for {id}"
            );
            archive::extract(&bytes, "src", &src, false)?;
        }
        verify_tree(&src, &catalog)?;
        fs::write(staging.path().join(BASE), &signed.manifest)?;
        let quarantine = tempfile::tempdir_in(cache)?;
        let damaged = quarantine.path().join("damaged");
        if snapshot.try_exists()? {
            fs::rename(&snapshot, &damaged)?;
        }
        if let Err(error) = fs::rename(staging.path(), &snapshot) {
            if damaged.try_exists()? {
                fs::rename(&damaged, &snapshot)?;
            }
            return Err(error.into());
        }
    }
    save_signed(&cache.join("active.json"), &signed)?;
    Ok(Some(snapshot.join("src")))
}

pub(super) fn resolve(
    bundled: &Path,
    online: bool,
    activate: bool,
    cancel: Option<&super::SyncCancellation<'_>>,
    warnings: &mut Vec<String>,
) -> Result<PathBuf> {
    if !bundled.join(BASE).try_exists()? {
        return Ok(bundled.to_owned());
    }
    let cache = crate::paths::require_home_dir()?.join(".hibi/cache/official-content");
    resolve_at(bundled, &cache, online, activate, cancel, warnings)
}

fn resolve_at(
    bundled: &Path,
    cache: &Path,
    online: bool,
    activate: bool,
    cancel: Option<&super::SyncCancellation<'_>>,
    warnings: &mut Vec<String>,
) -> Result<PathBuf> {
    let baseline = read(bundled)?;
    // Readers follow the atomically published index to a verified snapshot.
    // Only publishers need to serialize their generation checks and writes.
    let publisher = if online {
        fs::create_dir_all(cache)?;
        let lock = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(cache.join("sync.lock"))?;
        super::lock_source_file(lock, cancel)?
    } else {
        None
    };
    let cached = match current(cache, &baseline, PUBLIC_KEY) {
        Ok(cached) => cached,
        Err(error) => {
            warnings.push(format!(
                "Official content: cached snapshot is unavailable: {error:#}"
            ));
            None
        }
    };
    if publisher.is_some() && !cancel.is_some_and(|signal| signal.requested()) {
        let update = || {
            let client = Client::builder()
                .https_only(true)
                .connect_timeout(Duration::from_secs(3))
                .timeout(Duration::from_secs(20))
                .build()?;
            let base = format!("https://raw.githubusercontent.com/{REPO}/catalog");
            refresh(
                cache,
                &baseline,
                cached.as_ref().map(|(c, _)| c),
                cached.as_ref().map_or(bundled, |(_, p)| p.as_path()),
                PUBLIC_KEY,
                activate,
                |name, limit| fetch(&client, &format!("{base}/{name}"), limit),
            )
        };
        match update() {
            Ok(Some(root)) => return Ok(root),
            Ok(None) => {}
            Err(error) => warnings.push(format!("Official content: {error:#}")),
        }
    }
    Ok(cached
        .map(|(_, path)| path)
        .unwrap_or_else(|| bundled.to_owned()))
}

#[cfg(test)]
mod tests;
