/// Install and remove packages in a target root.
use std::io::Read;
use std::path::{Path, PathBuf};

use colored::Colorize;

use crate::db::{Database, FileRecord, PackageRecord};
use crate::error::VldError;
use crate::package::ParsedPackage;

/// Install a parsed package into the target root.
pub fn install(
    db: &Database,
    pkg: &ParsedPackage,
    root: &Path,
    dry_run: bool,
) -> Result<(), VldError> {
    let name = pkg.name();
    let version = pkg.version();

    // Check if already installed
    if db.is_installed(name) {
        let existing = db.get_package(name)?;
        if existing.version == version && existing.epoch == pkg.epoch() as i64 {
            return Err(VldError::AlreadyInstalled(
                name.to_string(),
                version.to_string(),
            ));
        }
        // Different version — upgrade path (simplified: remove old, install new)
        println!("{} {} ({} → {})", "upgrading".yellow(), name, existing.version, version);
    } else {
        println!("{} {} {}", "installing".green(), name, version);
    }

    if dry_run {
        println!("  {} (dry-run, nothing changed)", "dry-run".dimmed());
        return Ok(());
    }

    // Extract payload.tar.zst into root
    if !pkg.payload_bytes.is_empty() {
        extract_payload(&pkg.payload_bytes, root)?;
    }

    // Compute install size from file sizes
    let install_size = estimate_size(root, &pkg.files);

    // Build the package record for the database
    let meta = &pkg.manifest.package;
    let record = PackageRecord {
        name: name.to_string(),
        version: version.to_string(),
        epoch: pkg.epoch() as i64,
        description: meta.description.clone(),
        license: meta.license.clone(),
        architecture: meta.architecture.clone(),
        maintainer: meta.maintainer.clone(),
        install_size,
        install_date: chrono::Local::now().to_rfc3339(),
        source: "local".to_string(),
    };

    db.insert_package(&record, &pkg.files)?;
    db.log_transaction("install", name, "ok")?;

    println!(
        "  {} {} installed",
        "✓".green(),
        name
    );
    Ok(())
}

/// Remove an installed package from the target root.
pub fn remove(
    db: &Database,
    name: &str,
    root: &Path,
    dry_run: bool,
) -> Result<(), VldError> {
    // Verify it's installed
    let _ = db.get_package(name)?;

    let files = db.list_files(name)?;
    println!("{} {}", "removing".red(), name);

    if dry_run {
        println!("  {} (dry-run, nothing changed)", "dry-run".dimmed());
        for f in &files {
            println!("  would remove: {}", f.path);
        }
        return Ok(());
    }

    // Remove files in reverse order (deepest first for directories)
    let mut sorted_files: Vec<&FileRecord> = files.iter().collect();
    sorted_files.sort_by(|a, b| b.path.cmp(&a.path));

    for f in sorted_files {
        // Skip symlink entries (they have " -> " in path)
        let actual_path = f.path.split(" -> ").next().unwrap_or(&f.path);
        let on_disk = root.join(actual_path.trim_start_matches('/'));

        match f.file_type.as_str() {
            "f" if on_disk.exists() => {
                if let Err(e) = std::fs::remove_file(&on_disk) {
                    log::warn!("cannot remove {}: {e}", on_disk.display());
                }
            }
            "d" if on_disk.exists() => {
                // Remove directory only if empty; silently ignore non-empty dirs
                let _ = std::fs::remove_dir(&on_disk);
            }
            _ => {}
        }
    }

    db.remove_package(name)?;
    db.log_transaction("remove", name, "ok")?;

    println!("  {} {} removed", "✓".green(), name);
    Ok(())
}

/// Extract a payload.tar.zst archive into the target root.
fn extract_payload(payload_bytes: &[u8], root: &Path) -> Result<(), VldError> {
    let decoded = zstd::decode_all(std::io::Cursor::new(payload_bytes))
        .map_err(|e| VldError::Install(format!("payload decompression failed: {e}")))?;

    let mut archive = tar::Archive::new(std::io::Cursor::new(&decoded));

    for entry in archive.entries()
        .map_err(|e| VldError::Install(format!("cannot read payload entries: {e}")))?
    {
        let mut entry = entry
            .map_err(|e| VldError::Install(format!("bad payload entry: {e}")))?;

        let entry_path = entry
            .path()
            .map_err(|e| VldError::Install(format!("bad path in payload: {e}")))?
            .to_path_buf();

        // Strip leading ./ from paths produced by tar::Builder::append_dir_all
        let relative = strip_leading_dot(&entry_path);
        let dest = root.join(&relative);

        let ft = entry.header().entry_type();

        if ft.is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else if ft.is_symlink() {
            let link_target = entry
                .link_name()
                .map_err(|e| VldError::Install(format!("symlink target: {e}")))?
                .unwrap_or_default()
                .to_path_buf();

            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }

            if dest.exists() || dest.is_symlink() {
                let _ = std::fs::remove_file(&dest);
            }

            #[cfg(unix)]
            std::os::unix::fs::symlink(&link_target, &dest)?;
        } else {
            if let Some(parent) = dest.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)
                .map_err(|e| VldError::Install(format!("cannot read entry: {e}")))?;
            std::fs::write(&dest, &buf)?;

            // Preserve executable bit
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = entry.header().mode().unwrap_or(0o644);
                std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(mode))?;
            }
        }
    }

    Ok(())
}

fn strip_leading_dot(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    s.strip_prefix("./")
        .map(PathBuf::from)
        .unwrap_or_else(|| if s == "." { PathBuf::from("") } else { p.to_path_buf() })
}

/// Rough install size estimate by summing file sizes on disk.
fn estimate_size(root: &Path, files: &[FileRecord]) -> i64 {
    files.iter().filter(|f| f.file_type == "f").fold(0i64, |acc, f| {
        let on_disk = root.join(f.path.trim_start_matches('/'));
        acc + on_disk.metadata().map(|m| m.len() as i64).unwrap_or(0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Database;
    use crate::package::{self, Manifest, PackageMeta, Dependencies, Provides, Conflicts, ApplicationMeta};
    use tempfile::TempDir;

    fn make_hello_package(tmp: &TempDir) -> (ParsedPackage, PathBuf) {
        let files_dir = tmp.path().join("files");
        std::fs::create_dir_all(files_dir.join("usr/bin")).unwrap();
        std::fs::write(files_dir.join("usr/bin/hello-veldra"), b"#!/bin/sh\necho 'hello from veldra'\n").unwrap();

        let manifest = Manifest {
            package: PackageMeta {
                name: "hello-veldra".into(),
                version: "0.1.0".into(),
                epoch: 0,
                description: "Test package".into(),
                license: "MIT".into(),
                architecture: "x86_64".into(),
                maintainer: "Veldra Team".into(),
                source_url: String::new(),
                checksum: String::new(),
            },
            dependencies: Dependencies::default(),
            provides: Provides::default(),
            conflicts: Conflicts::default(),
        };

        let pkg_path = tmp.path().join("hello-veldra-0.1.0-x86_64.vldpkg");
        package::create_package(&manifest, &files_dir, None, &pkg_path).unwrap();
        let parsed = package::parse_package(&pkg_path).unwrap();
        (parsed, pkg_path)
    }

    #[test]
    fn test_install_and_remove() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();

        let db = Database::open(&root).unwrap();
        let (pkg, _) = make_hello_package(&tmp);

        install(&db, &pkg, &root, false).unwrap();
        assert!(db.is_installed("hello-veldra"));

        let installed_binary = root.join("usr/bin/hello-veldra");
        assert!(installed_binary.exists(), "binary should be installed at {}", installed_binary.display());

        remove(&db, "hello-veldra", &root, false).unwrap();
        assert!(!db.is_installed("hello-veldra"));
        assert!(!installed_binary.exists(), "binary should be removed");
    }

    #[test]
    fn test_install_dry_run() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();

        let db = Database::open(&root).unwrap();
        let (pkg, _) = make_hello_package(&tmp);

        install(&db, &pkg, &root, true).unwrap();
        // Dry-run should not install
        assert!(!db.is_installed("hello-veldra"));
    }

    #[test]
    fn test_remove_not_installed() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();

        let db = Database::open(&root).unwrap();
        let result = remove(&db, "nonexistent-pkg", &root, false);
        assert!(result.is_err());
    }
}
