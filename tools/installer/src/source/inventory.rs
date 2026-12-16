use std::cell::RefCell;
use std::collections::{HashMap, HashSet, VecDeque};
use std::marker::PhantomData;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Weak};

use anyhow::{Context, Result};

use super::{ResolvedSource, git};

const MAX_LINK_DEPTH: usize = 64;

thread_local! {
    // Nested settings and receipt operations reuse only this thread's exclusive locks.
    static WRITES: RefCell<HashMap<PathBuf, Weak<git::CacheLock>>> = RefCell::default();
}

fn held_write(cache: &Path) -> Option<Arc<git::CacheLock>> {
    WRITES.with(|held| held.borrow().get(cache).and_then(Weak::upgrade))
}

fn write_lock(cache: &Path) -> Result<Arc<git::CacheLock>> {
    if let Some(lock) = held_write(cache) {
        return Ok(lock);
    }
    let lock = Arc::new(git::write_lock_cache(cache)?);
    WRITES.with(|held| {
        let mut held = held.borrow_mut();
        held.retain(|_, lock| lock.strong_count() > 0);
        held.insert(cache.to_owned(), Arc::downgrade(&lock));
    });
    Ok(lock)
}

pub(crate) struct GitCacheReadLocks {
    root: PathBuf,
    cwd: PathBuf,
    checked: HashSet<PathBuf>,
    guards: HashMap<PathBuf, Arc<git::CacheLock>>,
}

impl GitCacheReadLocks {
    pub(crate) fn new() -> Result<Self> {
        Ok(Self {
            root: resolve_missing(&git::inventory_cache_root()?)?,
            cwd: std::env::current_dir()?,
            checked: HashSet::new(),
            guards: HashMap::new(),
        })
    }

    pub(crate) fn protect_path(&mut self, path: &Path) -> Result<()> {
        self.resolve_path(path).map(|_| ())
    }

    fn resolve_path(&mut self, path: &Path) -> Result<PathBuf> {
        let absolute = self.cwd.join(path);
        let mut remaining: VecDeque<_> = absolute
            .components()
            .map(|part| part.as_os_str().to_os_string())
            .collect();
        let mut resolved = PathBuf::new();
        let mut links = 0;
        while let Some(part) = remaining.pop_front() {
            match Path::new(&part).components().next() {
                Some(Component::Prefix(_) | Component::RootDir) => {
                    resolved.push(&part);
                    continue;
                }
                Some(Component::CurDir) => continue,
                Some(Component::ParentDir) => {
                    resolved.pop();
                    continue;
                }
                _ => {}
            }
            resolved.push(&part);
            self.protect_cache(&resolved)?;
            let metadata = match std::fs::symlink_metadata(&resolved) {
                Ok(metadata) => metadata,
                Err(error)
                    if matches!(
                        error.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    ) =>
                {
                    continue;
                }
                Err(error) => {
                    return Err(error).with_context(|| {
                        format!("Cannot inspect inventory path {}", resolved.display())
                    });
                }
            };
            if metadata.file_type().is_symlink() {
                links += 1;
                anyhow::ensure!(links <= MAX_LINK_DEPTH, "Too many inventory symbolic links");
                let target = std::fs::read_link(&resolved)?;
                resolved.pop();
                if target.is_absolute() {
                    resolved.clear();
                }
                for part in target.components().rev() {
                    remaining.push_front(part.as_os_str().to_os_string());
                }
            } else {
                #[cfg(windows)]
                {
                    resolved = resolved.canonicalize()?;
                    self.protect_cache(&resolved)?;
                }
            }
        }
        Ok(resolved)
    }

    fn cache_paths(&self, path: &Path) -> Option<(PathBuf, PathBuf)> {
        let name = path
            .strip_prefix(&self.root)
            .ok()
            .and_then(|suffix| suffix.components().next())
            .and_then(|part| part.as_os_str().to_str())?;
        let key = name.strip_suffix(".previous").unwrap_or(name);
        if key.len() != 64 || !key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let cache = self.root.join(key);
        let checkout = self.root.join(name);
        Some((cache, checkout))
    }

    fn protect_cache(&mut self, path: &Path) -> Result<()> {
        let Some((cache, checkout)) = self.cache_paths(path) else {
            return Ok(());
        };
        if self.checked.contains(&checkout) {
            return Ok(());
        }
        if !self.guards.contains_key(&cache) {
            std::fs::create_dir_all(&self.root)?;
            let lock = match held_write(&cache) {
                Some(lock) => lock,
                None => Arc::new(git::read_lock_cache(&cache)?),
            };
            self.guards.insert(cache, lock);
        }
        git::ensure_published_inventory(&checkout)?;
        self.checked.insert(checkout);
        Ok(())
    }
}

pub(crate) struct GitCacheWriteLocks {
    _locks: GitCacheReadLocks,
    // Exclusive lock reuse is scoped to the synchronous mutation thread.
    _thread: PhantomData<Rc<()>>,
}

impl GitCacheWriteLocks {
    pub(crate) fn new(paths: &[&Path]) -> Result<Self> {
        Self::with_reads(&[], paths)
    }

    pub(crate) fn with_reads(inputs: &[&Path], outputs: &[&Path]) -> Result<Self> {
        Self::acquire(GitCacheReadLocks::new()?, inputs, outputs)
    }

    fn acquire(mut reads: GitCacheReadLocks, inputs: &[&Path], outputs: &[&Path]) -> Result<Self> {
        let paths: Vec<_> = inputs.iter().chain(outputs).copied().collect();
        let resolved = paths
            .iter()
            .map(|path| reads.resolve_path(path))
            .collect::<Result<Vec<_>>>()?;
        let mut writes: Vec<_> = resolved[inputs.len()..]
            .iter()
            .filter_map(|path| reads.cache_paths(path).map(|(cache, _)| cache))
            .collect();
        writes.sort();
        writes.dedup();
        for cache in &writes {
            reads.guards.remove(cache);
        }
        // Existing source readers stay locked. Only the temporary probes above are released.
        for cache in writes {
            reads.guards.insert(cache.clone(), write_lock(&cache)?);
        }
        reads.checked.clear();
        for (path, original) in paths.iter().zip(resolved) {
            anyhow::ensure!(
                reads.resolve_path(path)? == original,
                "Destination link changed while it was being locked: {}",
                path.display()
            );
        }
        Ok(Self {
            _locks: reads,
            _thread: PhantomData,
        })
    }
}

pub(crate) fn lock_git_inventory(sources: &[ResolvedSource]) -> Result<GitCacheReadLocks> {
    let mut locks = GitCacheReadLocks::new()?;
    for source in sources {
        locks.protect_path(&source.path)?;
    }
    Ok(locks)
}

pub(crate) fn lock_git_files(files: &[&Path]) -> Result<GitCacheReadLocks> {
    let resolved = files
        .iter()
        .map(|file| {
            file.canonicalize()
                .with_context(|| format!("Cannot resolve Git source file {}", file.display()))
        })
        .collect::<Result<Vec<_>>>()?;
    let mut locks = GitCacheReadLocks::new()?;
    for (file, original) in files.iter().zip(resolved) {
        locks.protect_path(file)?;
        anyhow::ensure!(
            file.canonicalize()? == original,
            "Git source link changed since it was checked: {}",
            file.display()
        );
    }
    Ok(locks)
}

fn resolve_missing(path: &Path) -> Result<PathBuf> {
    let mut current = path;
    let mut missing = Vec::new();
    let mut base = loop {
        match current.canonicalize() {
            Ok(base) => break base,
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound
                        | std::io::ErrorKind::NotADirectory
                        | std::io::ErrorKind::PermissionDenied
                ) =>
            {
                let part = current
                    .components()
                    .next_back()
                    .context("Missing path root")?;
                missing.push(part.as_os_str().to_os_string());
                current = current.parent().context("Missing path parent")?;
            }
            Err(error) => return Err(error).context("Cannot resolve the Git cache directory"),
        }
    };
    for part in missing.into_iter().rev() {
        match Path::new(&part).components().next() {
            Some(Component::ParentDir) => {
                base.pop();
            }
            _ => base.push(part),
        }
    }
    Ok(base)
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    fn locks(root: &Path) -> Result<GitCacheReadLocks> {
        Ok(GitCacheReadLocks {
            root: resolve_missing(root)?,
            cwd: std::env::current_dir()?,
            checked: HashSet::new(),
            guards: HashMap::new(),
        })
    }

    fn checkout(root: &Path, key: &str) -> Result<PathBuf> {
        let cache = root.join(key.repeat(64));
        std::fs::create_dir_all(cache.join(".git"))?;
        Ok(cache)
    }

    fn writer(cache: &Path) -> Result<std::fs::File> {
        Ok(std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(cache.with_extension("lock"))?)
    }

    #[test]
    fn destination_writes_exclude_readers_and_publishers_until_completion() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = checkout(fixture.path(), "a")?;
        let target = cache.join("value");
        std::fs::write(&target, "before")?;
        let mutation = GitCacheWriteLocks::acquire(locks(fixture.path())?, &[], &[&target])?;
        assert!(writer(&cache)?.try_lock().is_err());
        assert!(writer(&cache)?.try_lock_shared().is_err());
        let root = fixture.path().to_owned();
        let file = target.clone();
        assert!(
            std::thread::spawn(move || locks(&root)?.protect_path(&file))
                .join()
                .unwrap()
                .is_err()
        );
        let mut nested = locks(fixture.path())?;
        nested.protect_path(&target)?;
        std::fs::write(&target, "after")?;
        drop(nested);
        drop(mutation);
        writer(&cache)?.try_lock()?;
        assert_eq!(std::fs::read_to_string(target)?, "after");
        Ok(())
    }

    #[test]
    fn intermediate_links_stay_shared_while_the_destination_is_exclusive() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = checkout(fixture.path(), "a")?;
        let b = checkout(fixture.path(), "b")?;
        std::fs::write(b.join("value"), "before")?;
        symlink(b.join("value"), a.join("link"))?;
        let mut source = locks(fixture.path())?;
        source.protect_path(&a)?;
        let mutation =
            GitCacheWriteLocks::acquire(locks(fixture.path())?, &[], &[&a.join("link")])?;
        writer(&a)?.try_lock_shared()?;
        assert!(writer(&a)?.try_lock().is_err());
        assert!(writer(&b)?.try_lock_shared().is_err());
        std::fs::write(a.join("link"), "after")?;
        assert_eq!(std::fs::read_to_string(b.join("value"))?, "after");
        drop(mutation);
        writer(&b)?.try_lock()?;
        Ok(())
    }

    #[test]
    fn removing_a_link_locks_its_parent_without_mutating_its_target() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = checkout(fixture.path(), "a")?;
        let target = cache.join("value");
        std::fs::write(&target, "keep")?;
        let directory = tempfile::tempdir()?;
        let link = directory.path().join("link");
        symlink(&target, &link)?;
        let mutation =
            GitCacheWriteLocks::acquire(locks(fixture.path())?, &[&link], &[directory.path()])?;
        writer(&cache)?.try_lock_shared()?;
        assert!(writer(&cache)?.try_lock().is_err());
        std::fs::remove_file(&link)?;
        assert_eq!(std::fs::read_to_string(&target)?, "keep");
        drop(mutation);
        writer(&cache)?.try_lock()?;
        Ok(())
    }

    #[test]
    fn a_source_read_cannot_be_implicitly_upgraded_to_a_destination_write() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = checkout(fixture.path(), "a")?;
        std::fs::write(cache.join("value"), "keep")?;
        let mut source = locks(fixture.path())?;
        source.protect_path(&cache)?;
        assert!(
            GitCacheWriteLocks::acquire(locks(fixture.path())?, &[], &[&cache.join("value")])
                .is_err()
        );
        assert_eq!(std::fs::read_to_string(cache.join("value"))?, "keep");
        assert!(writer(&cache)?.try_lock().is_err());
        drop(source);
        GitCacheWriteLocks::acquire(locks(fixture.path())?, &[], &[&cache.join("value")])?;
        Ok(())
    }

    #[test]
    fn a_late_destination_conflict_releases_earlier_exclusive_locks() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = checkout(fixture.path(), "a")?;
        let b = checkout(fixture.path(), "b")?;
        let c = checkout(fixture.path(), "c")?;
        let mut source = locks(fixture.path())?;
        source.protect_path(&a)?;
        let mut reader = locks(fixture.path())?;
        reader.protect_path(&c)?;
        assert!(GitCacheWriteLocks::acquire(locks(fixture.path())?, &[], &[&b, &c]).is_err());
        writer(&b)?.try_lock()?;
        assert!(writer(&a)?.try_lock().is_err());
        assert!(writer(&c)?.try_lock().is_err());
        Ok(())
    }

    #[test]
    fn file_mutations_preserve_a_busy_destination_and_work_after_release() -> Result<()> {
        use crate::component::{Component, ComponentType, InstallStatus};
        use crate::exec::test_support;
        use crate::fs::installer::{install_component, remove_component};

        let Some((root, _)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            return test_support::run(
                "source::inventory::tests::file_mutations_preserve_a_busy_destination_and_work_after_release",
                fixture.path(),
                "verify",
            );
        };
        let source = root.join("source.md");
        std::fs::write(&source, "replacement")?;
        let cache_root = git::inventory_cache_root()?;
        let cache = checkout(&cache_root, "a")?;
        std::fs::create_dir_all(cache.join("agents"))?;
        let file = cache.join("agents/value.md");
        std::fs::write(&file, "keep")?;
        let destination = root.join(".claude");
        std::fs::create_dir(&destination)?;
        symlink(cache.join("agents"), destination.join("agents"))?;
        let component = Component::new(
            ComponentType::Agents,
            "value.md".into(),
            source,
            destination.join("agents/value.md"),
            InstallStatus::Modified,
        );
        let publisher = writer(&cache)?;
        publisher.try_lock()?;
        for result in [
            install_component(&component, &root, &destination),
            remove_component(&component, &destination),
        ] {
            assert!(result.unwrap_err().to_string().contains("Git cache"));
        }
        assert_eq!(std::fs::read_to_string(&file)?, "keep");
        drop(publisher);
        install_component(&component, &root, &destination)?;
        assert_eq!(std::fs::read_to_string(&file)?, "replacement");
        remove_component(&component, &destination)?;
        assert!(!file.exists());
        Ok(())
    }

    #[test]
    fn registered_sidecars_respect_readers_of_the_original_link_parent() -> Result<()> {
        use crate::component::{Component, ComponentType, InstallStatus};
        use crate::exec::test_support;
        let Some((root, _)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            return test_support::run(
                "source::inventory::tests::registered_sidecars_respect_readers_of_the_original_link_parent",
                fixture.path(),
                "verify",
            );
        };
        let namespace = git::inventory_cache_root()?;
        let a = checkout(&namespace, "a")?;
        let b = checkout(&namespace, "b")?;
        std::fs::create_dir_all(a.join("styles"))?;
        std::fs::write(b.join("style.md"), "keep")?;
        symlink(b.join("style.md"), a.join("styles/value.md"))?;
        let destination = root.join(".claude");
        std::fs::create_dir(&destination)?;
        symlink(a.join("styles"), destination.join("output-styles"))?;
        let source = root.join("source.md");
        std::fs::write(&source, "replacement")?;
        let component = Component::new(
            ComponentType::OutputStyles,
            "value.md".into(),
            source,
            destination.join("output-styles/value.md"),
            InstallStatus::Modified,
        );
        let mut reader = GitCacheReadLocks::new()?;
        reader.protect_path(&a)?;
        let result = crate::fs::installer::install_component(&component, &root, &destination);
        assert!(
            result.is_err(),
            "A registered mutation bypassed its original parent's reader"
        );
        assert!(!a.join("styles/.hibi-component.lock").exists());
        assert_eq!(std::fs::read_to_string(b.join("style.md"))?, "keep");
        drop(reader);
        crate::fs::installer::install_component(&component, &root, &destination)?;
        assert_eq!(std::fs::read_to_string(b.join("style.md"))?, "replacement");
        assert!(a.join("styles/.hibi-component.lock").is_file());
        let c = checkout(&namespace, "c")?;
        let sidecar = a.join("styles/.hibi-component.lock");
        std::fs::remove_file(&sidecar)?;
        symlink(c.join("component-lock"), &sidecar)?;
        std::fs::write(b.join("style.md"), "keep")?;
        let publisher = writer(&c)?;
        publisher.try_lock()?;
        assert!(crate::fs::installer::install_component(&component, &root, &destination).is_err());
        assert_eq!(std::fs::read_to_string(b.join("style.md"))?, "keep");
        assert!(!c.join("component-lock").exists());
        drop(publisher);
        crate::fs::installer::install_component(&component, &root, &destination)?;
        assert!(c.join("component-lock").is_file());
        Ok(())
    }

    #[test]
    fn settings_sidecars_are_protected_before_settings_change() -> Result<()> {
        use crate::exec::test_support;
        let Some((root, _)) = test_support::fixture() else {
            let fixture = tempfile::tempdir()?;
            return test_support::run(
                "source::inventory::tests::settings_sidecars_are_protected_before_settings_change",
                fixture.path(),
                "verify",
            );
        };
        let cache = checkout(&git::inventory_cache_root()?, "a")?;
        let destination = root.join(".claude");
        std::fs::create_dir(&destination)?;
        let settings = destination.join("settings.json");
        std::fs::write(&settings, r#"{"env":{"KEEP":"user"}}"#)?;
        let before = std::fs::read(&settings)?;
        symlink(
            cache.join("settings-lock"),
            destination.join("settings.json.hibi.lock"),
        )?;
        let publisher = writer(&cache)?;
        publisher.try_lock()?;
        assert!(crate::fs::installer::set_output_style(&destination, "fixture").is_err());
        assert_eq!(std::fs::read(&settings)?, before);
        assert!(!cache.join("settings-lock").exists());
        drop(publisher);
        crate::fs::installer::set_output_style(&destination, "fixture")?;
        let stored: serde_json::Value = serde_json::from_slice(&std::fs::read(settings)?)?;
        assert_eq!(stored["env"]["KEEP"], "user");
        assert_eq!(stored["outputStyle"], "fixture");
        assert!(cache.join("settings-lock").is_file());
        Ok(())
    }

    #[test]
    fn every_cache_in_a_file_link_chain_stays_locked() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = checkout(fixture.path(), "a")?;
        let b = checkout(fixture.path(), "b")?;
        let c = checkout(fixture.path(), "c")?;
        std::fs::write(c.join("value"), "published")?;
        symlink(c.join("value"), b.join("link"))?;
        symlink(b.join("link"), a.join("link"))?;
        let mut guard = locks(fixture.path())?;
        guard.protect_path(&a.join("link"))?;
        assert_eq!(std::fs::read_to_string(a.join("link"))?, "published");
        for cache in [&a, &b, &c] {
            assert!(matches!(
                writer(cache)?.try_lock(),
                Err(std::fs::TryLockError::WouldBlock)
            ));
        }
        drop(guard);
        writer(&b)?.try_lock()?;
        Ok(())
    }

    #[test]
    fn a_dangling_link_locks_the_future_checkout() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = checkout(fixture.path(), "a")?;
        let b = fixture.path().join("b".repeat(64));
        symlink(b.join("future.md"), a.join("link"))?;
        let mut guard = locks(fixture.path())?;
        guard.protect_path(&a.join("link"))?;
        assert!(!a.join("link").exists());
        assert!(matches!(
            writer(&b)?.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        drop(guard);
        writer(&b)?.try_lock()?;
        Ok(())
    }

    #[test]
    fn relative_link_targets_keep_parent_directory_semantics() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = checkout(fixture.path(), "a")?;
        let b = checkout(fixture.path(), "b")?;
        std::fs::write(b.join("value"), "relative")?;
        symlink(
            PathBuf::from("..")
                .join(b.file_name().unwrap())
                .join("value"),
            a.join("link"),
        )?;
        let mut guard = locks(fixture.path())?;
        guard.cwd = a;
        guard.protect_path(Path::new("./link"))?;
        assert!(matches!(
            writer(&b)?.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        Ok(())
    }

    #[test]
    fn an_unpublished_target_cannot_be_read_after_its_writer_exits() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = checkout(fixture.path(), "b")?;
        std::fs::write(cache.join("value"), "unpublished")?;
        std::fs::write(
            cache.with_extension("publication-pending"),
            "hibi Git cache publication v1\n",
        )?;
        let link = fixture.path().join("local-link");
        symlink(cache.join("value"), &link)?;
        let error = locks(fixture.path())?.protect_path(&link).unwrap_err();
        assert_eq!(error.to_string(), "The Git cache has not been published");
        Ok(())
    }

    #[test]
    fn unrelated_writers_do_not_block_bundled_inventory() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let busy = checkout(fixture.path(), "b")?;
        let writer = writer(&busy)?;
        writer.lock()?;
        let bundled = fixture.path().join("bundled.md");
        std::fs::write(&bundled, "bundled")?;
        locks(fixture.path())?.protect_path(&bundled)?;
        assert_eq!(std::fs::read_to_string(bundled)?, "bundled");
        Ok(())
    }

    #[test]
    fn directory_links_to_previous_checkouts_lock_the_original_writer_key() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let cache = checkout(fixture.path(), "b")?;
        let previous = cache.with_extension("previous");
        std::fs::rename(&cache, &previous)?;
        std::fs::write(previous.join("value"), "previous")?;
        let link = fixture.path().join("local-directory");
        symlink(&previous, &link)?;
        let mut guard = locks(fixture.path())?;
        guard.protect_path(&link.join("value"))?;
        assert_eq!(std::fs::read_to_string(link.join("value"))?, "previous");
        assert!(matches!(
            writer(&cache)?.try_lock(),
            Err(std::fs::TryLockError::WouldBlock)
        ));
        Ok(())
    }

    #[test]
    fn symbolic_link_cycles_fail_without_hanging() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let a = fixture.path().join("a");
        let b = fixture.path().join("b");
        symlink(&b, &a)?;
        symlink(&a, &b)?;
        assert_eq!(
            locks(fixture.path())?
                .protect_path(&a)
                .unwrap_err()
                .to_string(),
            "Too many inventory symbolic links"
        );
        Ok(())
    }

    #[test]
    fn a_non_directory_catalog_parent_remains_an_absent_path() -> Result<()> {
        let fixture = tempfile::tempdir()?;
        let file = fixture.path().join("mcps");
        std::fs::write(&file, "ordinary file")?;
        let catalog = file.join("mcps.yaml");
        locks(fixture.path())?.protect_path(&catalog)?;
        assert!(!catalog.exists());
        Ok(())
    }

    #[test]
    fn unrelated_inaccessible_cache_directories_do_not_block_bundled_files() -> Result<()> {
        use std::os::unix::fs::PermissionsExt;
        let fixture = tempfile::tempdir()?;
        let private = fixture.path().join("private");
        std::fs::create_dir(&private)?;
        let bundled = fixture.path().join("bundled.md");
        std::fs::write(&bundled, "bundled")?;
        std::fs::set_permissions(&private, std::fs::Permissions::from_mode(0o000))?;
        let protected =
            locks(&private.join("git")).and_then(|mut guard| guard.protect_path(&bundled));
        std::fs::set_permissions(private, std::fs::Permissions::from_mode(0o755))?;
        protected?;
        assert_eq!(std::fs::read_to_string(bundled)?, "bundled");
        Ok(())
    }
}
