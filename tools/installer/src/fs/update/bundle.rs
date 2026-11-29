use super::{PUBLIC_KEY, REPO, archive, executable, fetch, origin, platform};
use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use semver::Version;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::Command};
use tempfile::TempDir;

fn digest(key: &str, sums: &[u8], signature: &[u8], asset: &str) -> Result<String> {
    let key = minisign_verify::PublicKey::decode(key)?;
    let sig = minisign_verify::Signature::decode(std::str::from_utf8(signature)?)?;
    key.verify(sums, &sig, false)
        .context("Invalid release signature")?;
    let mut matches = std::str::from_utf8(sums)?
        .lines()
        .filter_map(|line| line.split_once("  "))
        .filter_map(|(hash, name)| (name == asset).then_some(hash));
    let hash = matches
        .next()
        .context("Asset missing from signed checksums")?;
    ensure!(
        matches.next().is_none() && hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()),
        "Invalid checksum record"
    );
    Ok(hash.to_owned())
}

pub(super) fn probe(exe: &Path, version: &Version) -> Result<()> {
    let actual = origin::run(Command::new(exe).arg("--version"), 15)?;
    ensure!(
        actual.trim() == format!("hibi v{version} (Config Installer)"),
        "Unexpected installed executable version"
    );
    Ok(())
}

pub(super) fn install(client: &Client, root: &Path, version: &Version) -> Result<()> {
    let base = format!("https://github.com/{REPO}/releases/download/v{version}");
    let stage = download(client, root, version, &base, PUBLIC_KEY)?;
    #[cfg(windows)]
    {
        super::windows::replace(root, stage, version)
    }
    #[cfg(unix)]
    {
        activate(root, stage, version, |exe| {
            crate::exec::launch(&mut Command::new(exe))
        })
    }
}

fn download(
    client: &Client,
    root: &Path,
    version: &Version,
    base: &str,
    key: &str,
) -> Result<TempDir> {
    let (prefix, name) = if origin::is_app_bundle(root) {
        ("Hibi.app".to_owned(), format!("Hibi-{version}-macos.zip"))
    } else {
        let prefix = format!("hibi-ai-{version}-{}", platform());
        let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
        let name = format!("{prefix}.{ext}");
        (prefix, name)
    };
    let sums = fetch(client, &format!("{base}/checksums.txt"), 1 << 20)?;
    let sig = fetch(client, &format!("{base}/checksums.txt.minisig"), 8192)?;
    let hash = digest(key, &sums, &sig, &name)?;
    let bytes = fetch(client, &format!("{base}/{name}"), 256 << 20)?;
    stage(root, version, &prefix, &hash, &bytes)
}

fn stage(
    root: &Path,
    version: &Version,
    prefix: &str,
    hash: &str,
    bytes: &[u8],
) -> Result<TempDir> {
    ensure!(
        format!("{:x}", Sha256::digest(bytes)).eq_ignore_ascii_case(hash),
        "Archive checksum mismatch"
    );
    let mut staging = tempfile::Builder::new();
    staging.prefix(".hibi-update-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        staging.permissions(fs::Permissions::from_mode(0o700));
    }
    let stage = staging.tempdir_in(root.parent().context("Missing bundle parent")?)?;
    let next = stage.path().join("bundle");
    fs::create_dir(&next)?;
    let app = origin::is_app_bundle(root);
    archive::extract(bytes, prefix, &next, app || cfg!(windows))?;
    let resources = if app {
        ensure!(
            next.join("Contents/Info.plist").is_file()
                && next.join("Contents/Resources/Hibi.icns").is_file(),
            "Incomplete macOS application"
        );
        next.join("Contents/Resources")
    } else {
        next.clone()
    };
    ensure!(
        origin::marker_matches(&resources, &version.to_string())
            && resources.join("skills").is_dir()
            && resources.join("settings.json").is_file(),
        "Incomplete release bundle"
    );
    probe(&next.join(bundle_executable(root)), version)?;
    Ok(stage)
}

fn bundle_executable(installation: &Path) -> &'static str {
    if origin::is_app_bundle(installation) {
        "Contents/MacOS/hibi"
    } else {
        executable()
    }
}

#[cfg(unix)]
fn exchange(left: &Path, right: &Path) -> Result<()> {
    use std::{ffi::CString, os::unix::ffi::OsStrExt};
    let a = CString::new(left.as_os_str().as_bytes())?;
    let b = CString::new(right.as_os_str().as_bytes())?;
    // Both paths live on the same volume. The kernel exchanges the directory entries atomically.
    #[cfg(target_os = "macos")]
    let result = unsafe {
        libc::renameatx_np(
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_SWAP,
        )
    };
    #[cfg(target_os = "linux")]
    let result = unsafe {
        libc::syscall(
            libc::SYS_renameat2,
            libc::AT_FDCWD,
            a.as_ptr(),
            libc::AT_FDCWD,
            b.as_ptr(),
            libc::RENAME_EXCHANGE,
        )
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    anyhow::bail!("Directory exchange unsupported on this platform");
    #[cfg(any(target_os = "macos", target_os = "linux"))]
    if result != 0 {
        return Err(std::io::Error::last_os_error())
            .context("Cannot exchange installation directories");
    }
    Ok(())
}

#[cfg(unix)]
fn remove_replaced_files(previous: &Path, installed: &Path, signed_app: bool) -> Result<()> {
    use crate::source::catalog;
    use std::collections::BTreeMap;
    use std::io::ErrorKind;

    let resources = if origin::is_app_bundle(installed) {
        previous.join("Contents/Resources")
    } else {
        previous.to_owned()
    };
    let baseline = catalog::read(&resources).ok();
    let hashes: BTreeMap<_, _> = baseline
        .iter()
        .flat_map(|catalog| catalog.items.values())
        .flat_map(|item| &item.files)
        .map(|(name, file)| (Path::new(name), &file.sha256))
        .collect();
    for entry in walkdir::WalkDir::new(previous).contents_first(true) {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type().is_dir() {
            if let Err(error) = fs::remove_dir(path)
                && error.kind() != ErrorKind::DirectoryNotEmpty
            {
                return Err(error.into());
            }
            continue;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let relative = path.strip_prefix(previous)?;
        let asset = path.strip_prefix(&resources).ok();
        let owned = relative == Path::new(bundle_executable(installed))
            || (signed_app
                && matches!(
                    relative.to_str(),
                    Some("Contents/Info.plist" | "Contents/_CodeSignature/CodeResources")
                ))
            || asset == Some(Path::new(".hibi-bundle"))
            || (baseline.is_some() && asset == Some(Path::new(catalog::BASE)));
        let remove = if owned {
            true
        } else if let Some(hash) = asset.and_then(|name| hashes.get(name)) {
            let mut digest = Sha256::new();
            std::io::copy(&mut fs::File::open(path)?, &mut digest)?;
            format!("{:x}", digest.finalize()) == hash.as_str()
        } else {
            let other = installed.join(relative);
            let size = entry.metadata()?.len();
            other
                .symlink_metadata()
                .is_ok_and(|m| m.is_file() && m.len() == size)
                && fs::read(path)? == fs::read(other)?
        };
        if remove {
            fs::remove_file(path)?;
        }
    }
    Ok(())
}

#[cfg(unix)]
fn activate(
    root: &Path,
    stage: TempDir,
    version: &Version,
    launch: impl FnOnce(&Path) -> Result<()>,
) -> Result<()> {
    let lock = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(
            root.parent()
                .context("Missing bundle parent")?
                .join(".hibi-update.lock"),
        )?;
    lock.try_lock().context("Another update is running")?;
    ensure!(
        origin::direct_root(root, env!("CARGO_PKG_VERSION")),
        "Installed bundle changed"
    );
    let next = stage.path().join("bundle");
    let signed_app = origin::is_app_bundle(root)
        && origin::run(
            Command::new("/usr/bin/codesign")
                .args(["--verify", "--strict"])
                .arg(root),
            30,
        )
        .is_ok();
    exchange(root, &next)?;
    // A failed recovery must never drop the only copy of the previous installation.
    let backup = stage.keep();
    let exe = root.join(bundle_executable(root));
    if let Err(error) = probe(&exe, version).and_then(|()| launch(&exe)) {
        exchange(root, &next).with_context(|| {
            format!(
                "Restore the previous installation from {}",
                backup.join("bundle").display()
            )
        })?;
        fs::remove_dir_all(&backup)?;
        return Err(error).context("Update failed; previous installation restored");
    }
    remove_replaced_files(&next, root, signed_app).with_context(|| {
        format!(
            "Update installed; cleanup incomplete at {}",
            backup.display()
        )
    })?;
    if !next.try_exists()? {
        fs::remove_dir(backup)?;
    }
    Ok(())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn cleanup_keeps_custom_files_and_does_not_follow_links() -> Result<()> {
        let work = tempfile::tempdir()?;
        let old = work.path().join("old");
        let new = work.path().join("new");
        fs::create_dir_all(old.join("skills"))?;
        fs::create_dir(&new)?;
        fs::write(old.join("hibi"), "old executable")?;
        fs::write(new.join("hibi"), "new executable")?;
        let digest = format!("{:x}", Sha256::digest(b"official"));
        let item = serde_json::json!({
            "archive_sha256": "", "sha256": "", "targets": [],
            "files": {
                "skills/obsolete": {"sha256": digest, "mode": 420},
                "skills/edited": {"sha256": digest, "mode": 420}
            }
        });
        let catalog = serde_json::json!({
            "schema": 1, "generation": 1, "commit": "", "minimum_installer": "2.5.0",
            "content_sha256": "", "registrations": {}, "items": {"test": item}
        });
        fs::write(old.join("catalog-base.json"), catalog.to_string())?;
        fs::write(old.join("skills/obsolete"), "official")?;
        fs::write(old.join("skills/edited"), "user edits")?;
        std::os::unix::fs::symlink(&new, old.join("external"))?;
        remove_replaced_files(&old, &new, false)?;
        assert!(!old.join("hibi").exists());
        assert!(!old.join("skills/obsolete").exists());
        assert_eq!(fs::read(old.join("skills/edited"))?, b"user edits");
        assert!(old.join("external").is_symlink());
        assert_eq!(fs::read(new.join("hibi"))?, b"new executable");
        Ok(())
    }

    #[test]
    #[ignore = "run with tests/update_smoke.py and two isolated native builds"]
    fn signed_native_update() -> Result<()> {
        let work = std::path::PathBuf::from(std::env::var("HIBI_TEST_UPDATE_DIR")?);
        let version = Version::parse(&std::env::var("HIBI_TEST_NEXT_VERSION")?)?;
        let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
        let root = work.join(format!("hibi-ai-{current}-{}", platform()));
        let prefix = format!("hibi-ai-{version}-{}", platform());
        let asset = format!("{prefix}.tar.gz");
        let sums = fs::read(work.join("checksums.txt"))?;
        let sig = fs::read(work.join("checksums.txt.minisig"))?;
        let key = fs::read_to_string(work.join("fixture.pub"))?;
        let base = std::env::var("HIBI_TEST_UPDATE_URL")?;
        let client = Client::builder().no_proxy().build()?;
        let hash = digest(&key, &sums, &sig, &asset)?;
        assert!(digest(PUBLIC_KEY, &sums, &sig, &asset).is_err());
        assert!(digest(&key, b"changed", &sig, &asset).is_err());
        assert!(digest(&key, &sums, &sig, "other.tar.gz").is_err());
        assert!(stage(&root, &version, &prefix, &hash, b"damaged").is_err());
        let staged = || download(&client, &root, &version, &base, &key);
        assert!(
            activate(&root, staged()?, &version, |_| anyhow::bail!(
                "relaunch failed"
            ))
            .is_err()
        );
        probe(&root.join(executable()), &current)?;
        assert_eq!(fs::read_to_string(root.join("user-added-file"))?, "keep");
        activate(&root, staged()?, &version, |exe| {
            origin::run(
                Command::new("python3")
                    .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/update_smoke.py"))
                    .arg("--launch")
                    .arg(exe),
                45,
            )?;
            Ok(())
        })?;
        assert_eq!(
            fs::read_to_string(root.join("skills/probe"))?,
            version.to_string()
        );
        let backups = fs::read_dir(&work)?.collect::<std::io::Result<Vec<_>>>()?;
        let mut backups = backups.iter().filter(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .starts_with(".hibi-update-")
        });
        let preserved = backups
            .next()
            .expect("retained custom files")
            .path()
            .join("bundle");
        assert_eq!(fs::read(preserved.join("user-added-file"))?, b"keep");
        assert!(!preserved.join(executable()).exists());
        assert!(backups.next().is_none());
        assert!(origin::direct_root(&root, &version.to_string()));
        assert!(activate(&root, staged()?, &version, |_| Ok(())).is_err());
        #[cfg(target_os = "macos")]
        {
            let app = work.join("Renamed Hibi.app");
            let staged_app = || download(&client, &app, &version, &base, &key);
            assert!(
                activate(&app, staged_app()?, &version, |_| anyhow::bail!(
                    "launch failed"
                ))
                .is_err()
            );
            assert!(origin::direct_root(&app, &current.to_string()));
            activate(&app, staged_app()?, &version, |exe| {
                probe(exe, &version)?;
                origin::run(
                    Command::new("/usr/bin/codesign")
                        .args(["--verify", "--strict"])
                        .arg(&app),
                    15,
                )?;
                Ok(())
            })?;
            assert!(origin::direct_root(&app, &version.to_string()));
        }
        Ok(())
    }
}
