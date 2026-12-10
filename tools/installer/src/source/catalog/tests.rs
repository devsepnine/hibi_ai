use super::*;

#[test]
fn cache_only_resolution_returns_while_a_publisher_holds_the_lock() -> Result<()> {
    let bundled = tempfile::tempdir()?;
    fs::write(
        bundled.path().join(BASE),
        r#"{"schema":1,"generation":1,"commit":"base","minimum_installer":"1.0.0","content_sha256":"","registrations":{},"items":{}}"#,
    )?;
    let cache = tempfile::tempdir()?;
    fs::write(cache.path().join("active.json"), "damaged")?;
    let publisher = fs::File::create(cache.path().join("sync.lock"))?;
    publisher.lock()?;
    let (send, receive) = std::sync::mpsc::channel();
    let (path, warnings) = std::thread::scope(|scope| {
        scope.spawn(|| {
            let mut warnings = Vec::new();
            let path = resolve_at(
                bundled.path(),
                cache.path(),
                false,
                false,
                None,
                &mut warnings,
            );
            let _ = send.send((path, warnings));
        });
        let result = receive.recv_timeout(Duration::from_secs(3));
        drop(publisher);
        result
    })?;
    assert_eq!(path?, bundled.path());
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("cached snapshot is unavailable"));
    Ok(())
}

#[test]
fn cancelled_sync_uses_cached_content_while_the_publisher_lock_is_held() -> Result<()> {
    let bundled = tempfile::tempdir()?;
    fs::write(
        bundled.path().join(BASE),
        r#"{"schema":1,"generation":1,"commit":"base","minimum_installer":"1.0.0","content_sha256":"","registrations":{},"items":{}}"#,
    )?;
    let cache = tempfile::tempdir()?;
    let publisher = fs::File::create(cache.path().join("sync.lock"))?;
    publisher.lock()?;

    let (cancel_tx, cancel_rx) = std::sync::mpsc::channel();
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (result_tx, result_rx) = std::sync::mpsc::channel();
    let result = std::thread::scope(|scope| {
        let bundled = bundled.path();
        let cache = cache.path();
        scope.spawn(move || {
            let cancel = super::super::SyncCancellation {
                receiver: &cancel_rx,
                requested: std::cell::Cell::new(false),
            };
            let _ = started_tx.send(());
            let mut warnings = Vec::new();
            let result = resolve_at(bundled, cache, true, true, Some(&cancel), &mut warnings);
            let _ = result_tx.send((result, warnings));
        });
        let result = (|| -> Result<_> {
            started_rx.recv_timeout(Duration::from_secs(3))?;
            cancel_tx.send(())?;
            Ok(result_rx.recv_timeout(Duration::from_secs(3))?)
        })();
        drop(publisher);
        result
    })?;
    assert_eq!(result.0?, bundled.path());
    assert!(result.1.is_empty());
    assert!(!cache.path().join("active.json").exists());
    Ok(())
}

// The smoke driver generates and signs a fresh catalog with an ephemeral key.
// Production builds always use the embedded public key and HTTPS endpoint.
#[test]
#[ignore = "run with tools/installer/tests/content_smoke.py"]
fn signed_content_lifecycle() -> Result<()> {
    let dir = PathBuf::from(std::env::var_os("HIBI_CONTENT_FIXTURE").context("Missing fixture")?);
    let bundled = dir.join("bundle");
    let cache = dir.join("cache");
    fs::create_dir(&cache)?;
    let key = fs::read_to_string(dir.join("public.key"))?;
    let baseline = read(&bundled)?;
    let remote = dir.join("snapshot");
    let run = |activate: bool, bad: Option<&str>| -> Result<(Option<PathBuf>, Vec<String>)> {
        let mut fetched = Vec::new();
        let path = refresh(
            &cache,
            &baseline,
            None,
            &bundled,
            &key,
            activate,
            |name, _| {
                fetched.push(name.to_owned());
                let mut data = fs::read(remote.join(name))?;
                if bad == Some(name) || bad == Some("archive") && name.starts_with("items/") {
                    data[0] ^= 1;
                }
                Ok(data)
            },
        )?;
        Ok((path, fetched))
    };
    assert!(run(false, Some("catalog.json")).is_err());
    assert!(!cache.join("pending.json").exists());
    let (path, fetches) = run(false, None)?;
    assert!(path.is_none());
    assert_eq!(fetches, ["catalog.json", "catalog.json.minisig"]);
    assert!(pending_at(&cache, &baseline, &key)?.is_some());
    assert!(run(true, Some("archive")).is_err());
    assert!(!cache.join("active.json").exists());
    let (path, fetches) = run(true, None)?;
    assert_eq!(
        fetches.iter().filter(|f| f.starts_with("items/")).count(),
        1
    );
    let path = path.context("Snapshot was not activated")?;
    assert_eq!(
        fs::read_to_string(path.join("skills/demo/guide.md"))?,
        "new guide"
    );
    assert!(!path.join("skills/demo/old.md").exists());
    assert!(!path.join("skills/demo/guide-ko.md").exists());
    let (selected, cached) =
        current(&cache, &baseline, &key)?.context("Missing offline snapshot")?;
    assert_eq!(cached, path);
    assert!(pending_at(&cache, &selected, &key)?.is_none());
    let rejected = refresh(
        &cache,
        &baseline,
        Some(&selected),
        &path,
        &key,
        true,
        |name, _| Ok(fs::read(dir.join("incompatible").join(name))?),
    );
    assert!(
        rejected
            .unwrap_err()
            .to_string()
            .contains("Update the installer")
    );
    assert_eq!(current(&cache, &baseline, &key)?.unwrap().1, path);
    fs::write(path.join("skills/demo/guide.md"), "damaged")?;
    assert!(current(&cache, &baseline, &key).is_err());
    fs::write(cache.join("pending.json"), "damaged")?;
    let (repaired, _) = run(true, None)?;
    assert_eq!(repaired.as_ref(), Some(&path));
    assert_eq!(current(&cache, &baseline, &key)?.unwrap().1, path);
    let (_, downloads) = run(true, None)?;
    assert_eq!(downloads, ["catalog.json", "catalog.json.minisig"]);
    let cache_before_install = dir.join("metadata-only");
    fs::create_dir(&cache_before_install)?;
    let check_metadata = |folder: &str| {
        refresh(
            &cache_before_install,
            &baseline,
            None,
            &bundled,
            &key,
            false,
            |name, _| Ok(fs::read(dir.join(folder).join(name))?),
        )
    };
    check_metadata("snapshot")?;
    check_metadata("restored")?;
    assert!(pending_at(&cache_before_install, &baseline, &key)?.is_none());
    assert!(
        check_metadata("snapshot")
            .unwrap_err()
            .to_string()
            .contains("older")
    );
    Ok(())
}
