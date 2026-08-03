# Veldra Linux — Developer & Contributor Guide

Welcome to the Veldra Linux development guide. This document outlines how to build, test, and contribute to the Veldra Linux distribution.

## Architecture Highlights

- **Init System**: OpenRC (systemd-free, declarative dependency management)
- **C Library**: glibc (with multilib support for Steam & Wine)
- **Filesystem**: Btrfs by default (CoW snapshots `@`, `@home`, `@snapshots`)
- **Graphics Engine**: Wayland native (`vapp` standalone launcher with Cage/Gamescope backends)
- **Package Manager**: `vld` (Rust, SQLite database, `.vldpkg` format with ZSTD compression)

## Building System Components

### 1. Building `vapp` and `vld`

```bash
cargo build --workspace
cargo test --workspace
```

### 2. Creating a `.vldpkg` Package

```bash
cargo run --bin vld -- source build packages/hello-veldra
```

### 3. Building the Live ISO

```bash
sudo bash iso/build-iso.sh
```

### 4. Testing in QEMU

```bash
bash iso/test-qemu.sh
```

## Creating Desktop Profiles

Desktop profiles define standard graphical user environments without relying on systemd.
Profiles reside in `packages/profile-<name>` and are activated via `veldra-desktop`:

```bash
veldra-desktop list
veldra-desktop set hyprland
veldra-desktop start
```
