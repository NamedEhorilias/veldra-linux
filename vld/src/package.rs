/// .vldpkg format: parse and create package archives.
///
/// A .vldpkg is a tar+zstd archive containing:
///   manifest.toml       — package metadata
///   files.txt           — file list with BLAKE3 checksums
///   payload.tar.zst     — the actual files (paths relative to /)
///   signature.ed25519   — detached signature (optional in dev builds)
///   application.toml    — vapp metadata (optional, graphical apps only)
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::db::FileRecord;
use crate::error::VldError;

// ─── Manifest ────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub package: PackageMeta,
    #[serde(default)]
    pub dependencies: Dependencies,
    #[serde(default)]
    pub provides: Provides,
    #[serde(default)]
    pub conflicts: Conflicts,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageMeta {
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub epoch: u32,
    pub description: String,
    pub license: String,
    pub architecture: String,
    pub maintainer: String,
    #[serde(default)]
    pub source_url: String,
    #[serde(default)]
    pub checksum: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dependencies {
    #[serde(default)]
    pub runtime: Vec<String>,
    #[serde(default)]
    pub optional: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Provides {
    #[serde(default)]
    pub virtual_packages: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Conflicts {
    #[serde(default)]
    pub packages: Vec<String>,
}

// ─── Application metadata (vapp integration) ────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationMeta {
    #[serde(default)]
    pub graphical: bool,
    #[serde(default = "default_backend")]
    pub preferred_backend: String,
    #[serde(default = "default_true")]
    pub wayland: bool,
    #[serde(default = "default_true")]
    pub xwayland: bool,
    #[serde(default)]
    pub requires_portal: bool,
    #[serde(default)]
    pub requires_audio: bool,
    #[serde(default)]
    pub requires_secret_service: bool,
    #[serde(default)]
    pub multi_window: bool,
    #[serde(default)]
    pub desktop_required: bool,
    #[serde(default)]
    pub categories: Vec<String>,
    #[serde(default)]
    pub is_game: bool,
    #[serde(default)]
    pub is_electron: bool,
}

fn default_backend() -> String {
    "auto".into()
}
fn default_true() -> bool {
    true
}

impl Default for ApplicationMeta {
    fn default() -> Self {
        Self {
            graphical: false,
            preferred_backend: default_backend(),
            wayland: true,
            xwayland: true,
            requires_portal: false,
            requires_audio: false,
            requires_secret_service: false,
            multi_window: false,
            desktop_required: false,
            categories: vec![],
            is_game: false,
            is_electron: false,
        }
    }
}

// ─── Parsed package ──────────────────────────────────────────────────────────

/// A fully parsed .vldpkg ready for installation.
pub struct ParsedPackage {
    pub manifest: Manifest,
    pub files: Vec<FileRecord>,
    pub payload_bytes: Vec<u8>,
    pub application: Option<ApplicationMeta>,
    /// Original path the package was loaded from (used for diagnostics)
    #[allow(dead_code)]
    pub source_path: PathBuf,
}

impl ParsedPackage {
    pub fn name(&self) -> &str {
        &self.manifest.package.name
    }
    pub fn version(&self) -> &str {
        &self.manifest.package.version
    }
    pub fn epoch(&self) -> u32 {
        self.manifest.package.epoch
    }
}

// ─── Parse ───────────────────────────────────────────────────────────────────

/// Parse a .vldpkg file from disk.
pub fn parse_package(path: &Path) -> Result<ParsedPackage, VldError> {
    let data = std::fs::read(path)?;
    parse_package_bytes(&data, path)
}

fn parse_package_bytes(data: &[u8], source_path: &Path) -> Result<ParsedPackage, VldError> {
    // The outer archive is tar+zstd
    let decoded = zstd::decode_all(std::io::Cursor::new(data)).map_err(|e| {
        VldError::InvalidPackage(format!("zstd decode failed: {e}"))
    })?;

    let mut archive = tar::Archive::new(std::io::Cursor::new(&decoded));

    let mut manifest_toml: Option<String> = None;
    let mut files_txt: Option<String> = None;
    let mut payload_bytes: Option<Vec<u8>> = None;
    let mut app_toml: Option<String> = None;

    for entry in archive.entries().map_err(|e| {
        VldError::InvalidPackage(format!("cannot read archive entries: {e}"))
    })? {
        let mut entry = entry
            .map_err(|e| VldError::InvalidPackage(format!("bad archive entry: {e}")))?;
        let entry_path = entry.path()
            .map_err(|e| VldError::InvalidPackage(format!("bad path in archive: {e}")))?
            .to_string_lossy()
            .to_string();

        let mut buf = Vec::new();
        entry.read_to_end(&mut buf)
            .map_err(|e| VldError::InvalidPackage(format!("cannot read {entry_path}: {e}")))?;

        match entry_path.as_str() {
            "manifest.toml" => manifest_toml = Some(String::from_utf8_lossy(&buf).into()),
            "files.txt" => files_txt = Some(String::from_utf8_lossy(&buf).into()),
            "payload.tar.zst" => payload_bytes = Some(buf),
            "application.toml" => app_toml = Some(String::from_utf8_lossy(&buf).into()),
            _ => {} // signature.ed25519 and other extras are ignored for now
        }
    }

    let manifest_str = manifest_toml.ok_or_else(|| {
        VldError::InvalidPackage("missing manifest.toml in package".into())
    })?;
    let manifest: Manifest = toml::from_str(&manifest_str)?;

    let files_str = files_txt.unwrap_or_default();
    let files = parse_files_txt(&files_str);

    let payload = payload_bytes.unwrap_or_default();

    let application = app_toml.map(|toml_str| {
        toml::from_str::<toml::Value>(&toml_str)
            .ok()
            .and_then(|v| v.get("application").cloned())
            .and_then(|v| v.try_into::<ApplicationMeta>().ok())
            .unwrap_or_default()
    });

    Ok(ParsedPackage {
        manifest,
        files,
        payload_bytes: payload,
        application,
        source_path: source_path.to_path_buf(),
    })
}

/// Parse files.txt format: `BLAKE3:<hex>  <type>  <path>`
fn parse_files_txt(content: &str) -> Vec<FileRecord> {
    content
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .filter_map(|line| {
            let parts: Vec<&str> = line.splitn(3, "  ").collect();
            if parts.len() != 3 {
                return None;
            }
            let checksum = parts[0].trim().to_string();
            let file_type = parts[1].trim().to_string();
            let path = parts[2].trim().to_string();
            Some(FileRecord { path, checksum, file_type })
        })
        .collect()
}

// ─── Create ──────────────────────────────────────────────────────────────────

/// Build a .vldpkg archive from a manifest, files directory, and optional app metadata.
///
/// `files_dir` should contain the files at their final installation paths
/// (e.g., `files_dir/usr/bin/hello-veldra`).
///
/// Used by vld-build and tests. Will be exposed as the primary build API in Phase 3.
#[allow(dead_code)]
pub fn create_package(
    manifest: &Manifest,
    files_dir: &Path,
    application: Option<&ApplicationMeta>,
    output_path: &Path,
) -> Result<(), VldError> {
    // 1. Collect files and compute checksums
    let file_records = collect_and_hash_files(files_dir)?;

    // 2. Build payload.tar.zst from files_dir
    let payload_bytes = build_payload(files_dir)?;

    // 3. Build files.txt
    let files_txt = format_files_txt(&file_records);

    // 4. Serialise manifest
    let manifest_toml = toml::to_string_pretty(manifest)
        .map_err(|e| VldError::InvalidPackage(format!("cannot serialise manifest: {e}")))?;

    // 5. Assemble outer tar+zstd
    let mut outer_tar_buf: Vec<u8> = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut outer_tar_buf);

        append_bytes(&mut builder, "manifest.toml", manifest_toml.as_bytes())?;
        append_bytes(&mut builder, "files.txt", files_txt.as_bytes())?;
        append_bytes(&mut builder, "payload.tar.zst", &payload_bytes)?;

        if let Some(app) = application {
            let app_toml = format!("[application]\n{}", toml::to_string_pretty(app)
                .map_err(|e| VldError::InvalidPackage(format!("cannot serialise application: {e}")))?);
            append_bytes(&mut builder, "application.toml", app_toml.as_bytes())?;
        }

        builder.finish()?;
    }

    // 6. Compress the outer tar
    let compressed = zstd::encode_all(std::io::Cursor::new(&outer_tar_buf), 3)
        .map_err(|e| VldError::Install(format!("zstd encode failed: {e}")))?;

    std::fs::write(output_path, &compressed)?;
    Ok(())
}

/// Internal helper — append bytes as a named entry to a tar builder.
#[allow(dead_code)]
fn append_bytes<W: Write>(
    builder: &mut tar::Builder<W>,
    name: &str,
    data: &[u8],
) -> Result<(), VldError> {
    let mut header = tar::Header::new_gnu();
    header.set_size(data.len() as u64);
    header.set_mode(0o644);
    header.set_cksum();
    builder
        .append_data(&mut header, name, std::io::Cursor::new(data))
        .map_err(|e| VldError::Install(format!("tar append {name}: {e}")))
}

/// Walk `files_dir` and compute BLAKE3 checksums for all regular files.
#[allow(dead_code)]
fn collect_and_hash_files(files_dir: &Path) -> Result<Vec<FileRecord>, VldError> {
    let mut records = Vec::new();
    collect_recursive(files_dir, files_dir, &mut records)?;
    records.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(records)
}

fn collect_recursive(
    root: &Path,
    current: &Path,
    records: &mut Vec<FileRecord>,
) -> Result<(), VldError> {
    for entry in std::fs::read_dir(current)? {
        let entry = entry?;
        let path = entry.path();
        let ft = entry.file_type()?;

        // Compute path relative to root, with leading /
        let rel = path
            .strip_prefix(root)
            .map_err(|e| VldError::Install(format!("path error: {e}")))?;
        let install_path = format!("/{}", rel.to_string_lossy());

        if ft.is_dir() {
            records.push(FileRecord {
                path: install_path.clone(),
                checksum: "BLAKE3:0000000000000000000000000000000000000000000000000000000000000000".into(),
                file_type: "d".into(),
            });
            collect_recursive(root, &path, records)?;
        } else if ft.is_symlink() {
            let target = std::fs::read_link(&path)?;
            records.push(FileRecord {
                path: format!("{} -> {}", install_path, target.display()),
                checksum: "BLAKE3:0000000000000000000000000000000000000000000000000000000000000000".into(),
                file_type: "l".into(),
            });
        } else if ft.is_file() {
            let data = std::fs::read(&path)?;
            let hash = blake3::hash(&data);
            records.push(FileRecord {
                path: install_path,
                checksum: format!("BLAKE3:{}", hash.to_hex()),
                file_type: "f".into(),
            });
        }
    }
    Ok(())
}

/// Build payload.tar.zst from the files directory.
#[allow(dead_code)]
fn build_payload(files_dir: &Path) -> Result<Vec<u8>, VldError> {
    let mut tar_buf: Vec<u8> = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_buf);
        builder.append_dir_all(".", files_dir)?;
        builder.finish()?;
    }
    let compressed = zstd::encode_all(std::io::Cursor::new(&tar_buf), 3)
        .map_err(|e| VldError::Install(format!("payload compress: {e}")))?;
    Ok(compressed)
}

#[allow(dead_code)]
fn format_files_txt(records: &[FileRecord]) -> String {
    records
        .iter()
        .map(|f| format!("{}  {}  {}", f.checksum, f.file_type, f.path))
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    fn sample_manifest() -> Manifest {
        Manifest {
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
        }
    }

    #[test]
    fn test_create_and_parse_package() {
        let tmp = TempDir::new().unwrap();
        let files_dir = tmp.path().join("files");
        std::fs::create_dir_all(files_dir.join("usr/bin")).unwrap();
        std::fs::write(files_dir.join("usr/bin/hello-veldra"), b"#!/bin/sh\necho hello\n").unwrap();

        let out_path = tmp.path().join("hello-veldra-0.1.0-x86_64.vldpkg");
        create_package(&sample_manifest(), &files_dir, None, &out_path).unwrap();

        assert!(out_path.exists());

        // Parse it back
        let parsed = parse_package(&out_path).unwrap();
        assert_eq!(parsed.name(), "hello-veldra");
        assert_eq!(parsed.version(), "0.1.0");
        assert!(!parsed.payload_bytes.is_empty());
    }

    #[test]
    fn test_create_package_with_app_meta() {
        let tmp = TempDir::new().unwrap();
        let files_dir = tmp.path().join("files");
        std::fs::create_dir_all(&files_dir).unwrap();
        std::fs::write(files_dir.join("dummy"), b"dummy").unwrap();

        let app = ApplicationMeta {
            graphical: true,
            preferred_backend: "cage".into(),
            ..Default::default()
        };

        let out_path = tmp.path().join("test.vldpkg");
        create_package(&sample_manifest(), &files_dir, Some(&app), &out_path).unwrap();

        let parsed = parse_package(&out_path).unwrap();
        let app_meta = parsed.application.unwrap();
        assert!(app_meta.graphical);
        assert_eq!(app_meta.preferred_backend, "cage");
    }

    #[test]
    fn test_parse_files_txt() {
        let input = "BLAKE3:abc123  f  /usr/bin/hello\nBLAKE3:def456  d  /usr/share/hello";
        let files = parse_files_txt(input);
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].path, "/usr/bin/hello");
        assert_eq!(files[0].file_type, "f");
        assert_eq!(files[1].file_type, "d");
    }

    #[test]
    fn test_parse_invalid_package() {
        let result = parse_package_bytes(b"not a valid archive", Path::new("test.vldpkg"));
        assert!(result.is_err());
    }
}
