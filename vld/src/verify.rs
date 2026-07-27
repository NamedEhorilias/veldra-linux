/// Package integrity verification.
///
/// Checks each installed file against the BLAKE3 checksum stored in the database.
use std::path::Path;

use colored::Colorize;

use crate::db::Database;
use crate::error::VldError;

pub struct VerifyResult {
    pub package: String,
    pub ok: usize,
    pub missing: Vec<String>,
    pub modified: Vec<String>,
}

impl VerifyResult {
    pub fn is_clean(&self) -> bool {
        self.missing.is_empty() && self.modified.is_empty()
    }
}

/// Verify a single installed package.
pub fn verify_package(
    db: &Database,
    name: &str,
    root: &Path,
) -> Result<VerifyResult, VldError> {
    let files = db.list_files(name)?;

    let mut ok = 0;
    let mut missing = Vec::new();
    let mut modified = Vec::new();

    for f in &files {
        // Directories and symlinks: just check existence
        let actual_path = f.path.split(" -> ").next().unwrap_or(&f.path);
        let on_disk = root.join(actual_path.trim_start_matches('/'));

        match f.file_type.as_str() {
            "d" => {
                if on_disk.exists() {
                    ok += 1;
                } else {
                    missing.push(f.path.clone());
                }
            }
            "l" => {
                if on_disk.exists() || on_disk.is_symlink() {
                    ok += 1;
                } else {
                    missing.push(f.path.clone());
                }
            }
            "f" => {
                if !on_disk.exists() {
                    missing.push(f.path.clone());
                    continue;
                }

                // Verify checksum if it's a BLAKE3 hash (not a placeholder)
                if f.checksum.starts_with("BLAKE3:") && f.checksum.len() > 7 {
                    let stored_hex = &f.checksum[7..];
                    // Skip placeholder zeroed hashes (e.g., for dirs stored as files)
                    if stored_hex == "0000000000000000000000000000000000000000000000000000000000000000" {
                        ok += 1;
                        continue;
                    }
                    match std::fs::read(&on_disk) {
                        Ok(data) => {
                            let actual = blake3::hash(&data).to_hex().to_string();
                            if actual == stored_hex {
                                ok += 1;
                            } else {
                                modified.push(f.path.clone());
                            }
                        }
                        Err(e) => {
                            log::warn!("cannot read {}: {e}", on_disk.display());
                            missing.push(f.path.clone());
                        }
                    }
                } else {
                    ok += 1; // No hash stored — cannot verify
                }
            }
            _ => ok += 1,
        }
    }

    Ok(VerifyResult { package: name.to_string(), ok, missing, modified })
}

/// Verify all installed packages and print a report.
pub fn verify_all(db: &Database, root: &Path) -> Result<bool, VldError> {
    let packages = db.list_packages()?;
    if packages.is_empty() {
        println!("No packages installed.");
        return Ok(true);
    }

    let mut all_clean = true;
    for pkg in &packages {
        let result = verify_package(db, &pkg.name, root)?;
        print_result(&result);
        if !result.is_clean() {
            all_clean = false;
        }
    }
    Ok(all_clean)
}

/// Print verification result for one package.
pub fn print_result(result: &VerifyResult) {
    if result.is_clean() {
        println!("  {} {}  ({} files ok)", "✓".green(), result.package, result.ok);
    } else {
        println!("  {} {}", "✗".red(), result.package);
        for path in &result.missing {
            println!("    {} MISSING: {}", "✗".red(), path);
        }
        for path in &result.modified {
            println!("    {} MODIFIED: {}", "!".yellow(), path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{Database, FileRecord, PackageRecord};
    use tempfile::TempDir;

    fn make_installed_pkg(db: &Database, root: &Path, name: &str, binary_content: &[u8]) {
        let binary_path = root.join("usr/bin").join(name);
        std::fs::create_dir_all(binary_path.parent().unwrap()).unwrap();
        std::fs::write(&binary_path, binary_content).unwrap();

        let hash = blake3::hash(binary_content);
        let checksum = format!("BLAKE3:{}", hash.to_hex());

        let record = PackageRecord {
            name: name.to_string(),
            version: "1.0".to_string(),
            epoch: 0,
            description: String::new(),
            license: "MIT".into(),
            architecture: "x86_64".into(),
            maintainer: "test".into(),
            install_size: binary_content.len() as i64,
            install_date: "2026-01-01T00:00:00+00:00".into(),
            source: "local".into(),
        };
        let files = vec![FileRecord {
            path: format!("/usr/bin/{name}"),
            checksum,
            file_type: "f".into(),
        }];
        db.insert_package(&record, &files).unwrap();
    }

    #[test]
    fn test_verify_clean_package() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let db = Database::open(&root).unwrap();

        make_installed_pkg(&db, &root, "hello-veldra", b"#!/bin/sh\necho hello\n");

        let result = verify_package(&db, "hello-veldra", &root).unwrap();
        assert!(result.is_clean());
        assert_eq!(result.ok, 1);
        assert!(result.missing.is_empty());
        assert!(result.modified.is_empty());
    }

    #[test]
    fn test_verify_missing_file() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let db = Database::open(&root).unwrap();

        make_installed_pkg(&db, &root, "hello-veldra", b"#!/bin/sh\necho hello\n");

        // Delete the installed binary
        std::fs::remove_file(root.join("usr/bin/hello-veldra")).unwrap();

        let result = verify_package(&db, "hello-veldra", &root).unwrap();
        assert!(!result.is_clean());
        assert_eq!(result.missing.len(), 1);
    }

    #[test]
    fn test_verify_modified_file() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path().join("root");
        std::fs::create_dir_all(&root).unwrap();
        let db = Database::open(&root).unwrap();

        make_installed_pkg(&db, &root, "hello-veldra", b"#!/bin/sh\necho hello\n");

        // Modify the installed binary
        std::fs::write(root.join("usr/bin/hello-veldra"), b"tampered content").unwrap();

        let result = verify_package(&db, "hello-veldra", &root).unwrap();
        assert!(!result.is_clean());
        assert_eq!(result.modified.len(), 1);
    }
}
