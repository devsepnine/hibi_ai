use super::{Catalog, Item};
use crate::distribution::archive;
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::Path,
};

pub(super) fn verify_tree(root: &Path, catalog: &Catalog) -> Result<()> {
    let expected: BTreeMap<_, _> = catalog
        .items
        .values()
        .flat_map(|item| &item.files)
        .collect();
    let mut found = BTreeSet::new();
    for entry in walkdir::WalkDir::new(root).min_depth(1) {
        let entry = entry?;
        if entry.file_type().is_dir() {
            continue;
        }
        ensure!(
            entry.file_type().is_file(),
            "Unexpected link in official content"
        );
        let relative = entry
            .path()
            .strip_prefix(root)?
            .to_str()
            .context("Invalid content filename")?
            .replace('\\', "/");
        let record = expected
            .get(&relative)
            .context("Unexpected file in official content")?;
        let actual = Sha256::digest(fs::read(entry.path())?);
        ensure!(
            format!("{actual:x}") == record.sha256,
            "Content checksum mismatch for {relative}"
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            ensure!(
                entry.metadata()?.permissions().mode() & 0o111 == record.mode & 0o111,
                "Incorrect executable mode for {relative}"
            );
        }
        found.insert(relative);
    }
    ensure!(
        found.len() == expected.len(),
        "Missing file in official content"
    );
    Ok(())
}

pub(super) fn copy_verified(seed: &Path, dest: &Path, item: &Item) -> Result<bool> {
    // Package managers can normalize permissions or line endings. Reuse only
    // canonical bytes and restore the signed file mode in the staging tree.
    let mut files = Vec::new();
    for (name, record) in &item.files {
        let path = archive::relative(Path::new("src").join(name).as_path(), "src")?;
        let bytes = match fs::read(seed.join(&path)) {
            Ok(data) if format!("{:x}", Sha256::digest(&data)) == record.sha256 => data,
            _ => return Ok(false),
        };
        files.push((dest.join(path), bytes, record.mode));
    }
    for (path, bytes, _mode) in files {
        fs::create_dir_all(path.parent().context("Missing item directory")?)?;
        let mut file = fs::File::create_new(path)?;
        file.write_all(&bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o644 | (_mode & 0o111)))?;
        }
    }
    Ok(true)
}
