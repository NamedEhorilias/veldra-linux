# Veldra Linux

Veldra Linux is a fast, lightweight, rolling-release x86_64 operating system designed for daily desktop use, development, and gaming.

It provides a clean, bloat-free base with KDE Plasma 6, instant package management, out-of-the-box multimedia/gaming support, and an interactive terminal installer.

Read this document in Russian: [README_RU.md](README_RU.md)

---

## Key Highlights

- Desktop Experience: Full KDE Plasma 6 environment with multi-monitor configuration (kscreen), display scaling, audio routing via PipeWire, and SDDM display manager.
- Fast Package Management: Uses binary package management (vld / pacman) with access to 13,000+ packages from core, extra, and multilib repositories.
- Low Resource Usage: Idle RAM consumption is around 650-800 MB for KDE Plasma 6, and under 200 MB in text console mode.
- Gaming and 32-bit Compatibility: Multilib repository enabled by default for Steam, Wine, Proton, and proprietary graphics drivers.
- Clean Background State: No heavy file indexing services, crash dump uploaders, or background telemetry.
- Interactive TUI Installer: veldra-install provides a 6-step guided setup supporting both clean installations and dual-boot configurations alongside Windows or other Linux distributions.

---

## System Requirements

- Processor: 64-bit x86_64 CPU (Intel Core 2 Duo / AMD Athlon 64 or newer)
- Memory: 2 GB RAM minimum (4 GB recommended for desktop use)
- Storage: 15 GB free disk space (30 GB+ recommended)
- Graphics: Intel, AMD, or NVIDIA GPU with KMS / OpenGL support
- Firmware: UEFI (recommended) or Legacy BIOS

---

## Quick Start

### 1. Download the Live ISO

Get the latest release image from the repository releases:
- File: veldra-0.1.0-live-amd64.iso
- Size: ~1.6 GB
- Target: x86_64 UEFI & Legacy BIOS

### 2. Write to USB Drive

On Linux:
```bash
sudo dd if=veldra-0.1.0-live-amd64.iso of=/dev/sdX bs=4M status=progress oflag=sync
```
(Replace /dev/sdX with your target USB device path).

Alternatively, copy the ISO file to a Ventoy drive or write it using Rufus in DD mode.

### 3. Boot and Install

1. Insert the USB drive and boot your machine.
2. Select your USB drive in the boot menu (usually F12, F11, F8, or Esc).
3. The installer starts automatically on TTY1. If needed, launch it manually:
```bash
sudo veldra-install
```
4. Follow the interactive prompts to configure network, keyboard layout, partitioning, and user credentials.

For a detailed walkthrough, refer to [INSTALL.md](INSTALL.md).

---

## Documentation

- [Installation Guide](INSTALL.md): Complete installation walkthrough and dual-boot instructions.
- [User Guide and Tutorials](TUTORIALS.md): Post-install setup, package installation, gaming, and customization.
- [Architecture](docs/ARCHITECTURE.md): Technical overview of the internal components.

---

## License

Core scripts and installer utilities are distributed under the MIT License.
Branding assets copyright (c) Veldra Linux Project.
