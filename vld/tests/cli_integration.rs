/// Integration tests for the vld CLI binary.
use assert_cmd::Command;
use predicates::prelude::*;
use tempfile::TempDir;

fn vld() -> Command {
    Command::cargo_bin("vld").expect("vld binary should be compiled")
}

// ─── Basic CLI ────────────────────────────────────────────────────────────────

#[test]
fn version_exits_zero() {
    vld().arg("--version").assert().success();
}

#[test]
fn version_contains_vld() {
    vld()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("vld"));
}

#[test]
fn help_exits_zero() {
    vld().arg("--help").assert().success();
}

#[test]
fn help_mentions_subcommands() {
    vld()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("install"))
        .stdout(predicate::str::contains("remove"))
        .stdout(predicate::str::contains("list"))
        .stdout(predicate::str::contains("verify"));
}

// ─── vld list ────────────────────────────────────────────────────────────────

#[test]
fn list_with_empty_root_exits_zero() {
    let tmp = TempDir::new().unwrap();
    vld()
        .args(["list", "--root", tmp.path().to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("No packages installed"));
}

// ─── vld install + verify + files + remove cycle ─────────────────────────────

fn build_hello_package(tmp: &TempDir) -> std::path::PathBuf {
    // Build a hello-veldra .vldpkg programmatically using the vld library
    // (same code path as the unit tests, but from the integration test perspective)
    use std::process::Command as Proc;

    // Write a small Rust helper binary call via cargo test
    // Instead, we create the package using direct file operations that mirror
    // what vld-build will eventually do.

    let files_dir = tmp.path().join("files");
    std::fs::create_dir_all(files_dir.join("usr/bin")).unwrap();
    std::fs::write(
        files_dir.join("usr/bin/hello-veldra"),
        b"#!/bin/sh\necho 'hello from veldra'\n",
    )
    .unwrap();

    // Create package using the vld build helper script
    let pkg_path = tmp.path().join("hello-veldra-0.1.0-x86_64.vldpkg");

    // Use the Rust build_hello_veldra helper from build_helper module
    build_hello_veldra_pkg(&files_dir, &pkg_path);
    pkg_path
}

/// Build the hello-veldra test package using the vld Rust API directly.
fn build_hello_veldra_pkg(files_dir: &std::path::Path, out: &std::path::Path) {
    // We inline the package creation here since vld-build CLI isn't implemented yet.
    // This mirrors what vld source build will do in Phase 3.
    use std::io::{Read, Write};

    let manifest_toml = r#"
[package]
name = "hello-veldra"
version = "0.1.0"
epoch = 0
description = "Test package for Veldra Linux"
license = "MIT"
architecture = "x86_64"
maintainer = "Veldra Team"
source_url = ""
checksum = ""

[dependencies]
[provides]
[conflicts]
"#;

    // Build payload tar.zst
    let mut tar_buf: Vec<u8> = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut tar_buf);
        builder.append_dir_all(".", files_dir).unwrap();
        builder.finish().unwrap();
    }
    let payload =
        zstd::encode_all(std::io::Cursor::new(&tar_buf), 3).unwrap();

    // Compute file checksums
    let binary = files_dir.join("usr/bin/hello-veldra");
    let data = std::fs::read(&binary).unwrap();
    let hash = blake3::hash(&data);
    let files_txt = format!(
        "BLAKE3:{}  f  /usr/bin/hello-veldra\n",
        hash.to_hex()
    );

    // Assemble outer tar.zst
    let mut outer_buf: Vec<u8> = Vec::new();
    {
        let mut builder = tar::Builder::new(&mut outer_buf);

        let append = |b: &mut tar::Builder<&mut Vec<u8>>, name: &str, content: &[u8]| {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            b.append_data(&mut header, name, std::io::Cursor::new(content))
                .unwrap();
        };

        append(&mut builder, "manifest.toml", manifest_toml.as_bytes());
        append(&mut builder, "files.txt", files_txt.as_bytes());
        append(&mut builder, "payload.tar.zst", &payload);
        builder.finish().unwrap();
    }
    let compressed =
        zstd::encode_all(std::io::Cursor::new(&outer_buf), 3).unwrap();
    std::fs::write(out, &compressed).unwrap();
}

#[test]
fn install_verify_files_remove_cycle() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("root");
    std::fs::create_dir_all(&root).unwrap();

    let pkg = build_hello_package(&tmp);

    // Install
    vld()
        .args([
            "install",
            pkg.to_str().unwrap(),
            "--root",
            root.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Verify installed binary exists
    assert!(
        root.join("usr/bin/hello-veldra").exists(),
        "binary should be installed"
    );

    // List — should show the package
    vld()
        .args(["list", "--root", root.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-veldra"));

    // Info
    vld()
        .args(["info", "--root", root.to_str().unwrap(), "hello-veldra"])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-veldra"));

    // Files
    vld()
        .args(["files", "--root", root.to_str().unwrap(), "hello-veldra"])
        .assert()
        .success()
        .stdout(predicate::str::contains("/usr/bin/hello-veldra"));

    // Owner
    vld()
        .args([
            "owner",
            "--root",
            root.to_str().unwrap(),
            "/usr/bin/hello-veldra",
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("hello-veldra"));

    // Verify integrity
    vld()
        .args([
            "verify",
            "--root",
            root.to_str().unwrap(),
            "hello-veldra",
        ])
        .assert()
        .success();

    // Remove
    vld()
        .args([
            "remove",
            "hello-veldra",
            "--root",
            root.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Binary should be gone
    assert!(
        !root.join("usr/bin/hello-veldra").exists(),
        "binary should be removed"
    );

    // List — should be empty again
    vld()
        .args(["list", "--root", root.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("No packages installed"));
}

#[test]
fn verify_tampered_file_fails() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("root");
    std::fs::create_dir_all(&root).unwrap();

    let pkg = build_hello_package(&tmp);

    vld()
        .args([
            "install",
            pkg.to_str().unwrap(),
            "--root",
            root.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Tamper with the installed binary
    std::fs::write(root.join("usr/bin/hello-veldra"), b"tampered!").unwrap();

    // Verify should fail
    vld()
        .args([
            "verify",
            "--root",
            root.to_str().unwrap(),
            "hello-veldra",
        ])
        .assert()
        .failure();
}

#[test]
fn install_dry_run_does_not_install() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("root");
    std::fs::create_dir_all(&root).unwrap();

    let pkg = build_hello_package(&tmp);

    vld()
        .args([
            "install",
            pkg.to_str().unwrap(),
            "--dry-run",
            "--root",
            root.to_str().unwrap(),
        ])
        .assert()
        .success();

    // Should not be installed
    assert!(
        !root.join("usr/bin/hello-veldra").exists(),
        "dry-run should not install anything"
    );
}

// ─── vld history ─────────────────────────────────────────────────────────────

#[test]
fn history_empty_root_exits_zero() {
    let tmp = TempDir::new().unwrap();
    let root = tmp.path().join("root");
    std::fs::create_dir_all(&root).unwrap();

    vld()
        .args(["history", "--root", root.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("No transactions"));
}

// ─── vld doctor ──────────────────────────────────────────────────────────────

#[test]
fn doctor_exits_without_crash() {
    vld().arg("doctor").assert().success();
}

// ─── vld search / update / upgrade stubs ─────────────────────────────────────

#[test]
fn search_exits_zero_with_stub_message() {
    vld()
        .args(["search", "firefox"])
        .assert()
        .success()
        .stdout(predicate::str::contains("not yet implemented"));
}

#[test]
fn update_exits_zero_with_stub_message() {
    vld()
        .arg("update")
        .assert()
        .success()
        .stdout(predicate::str::contains("not yet implemented"));
}

#[test]
fn repo_list_exits_zero() {
    vld().args(["repo", "list"]).assert().success();
}
