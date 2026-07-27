# Changelog

All notable changes to Veldra Linux will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added — Phase 0: Architecture (2026-07-27)
- Project structure created
- Architecture decisions documented:
  - Init system: OpenRC
  - C library: glibc (with multilib)
  - Filesystem: Btrfs (default), ext4 (supported)
  - Bootloader: Limine (primary), GRUB (optional)
  - initramfs: mkinitcpio
  - Bootstrap: Void Linux glibc seed with 3-stage rebuild
- Branding assets:
  - Official logo (PNG source)
  - SVG versions: black, white, symbolic, small
  - ASCII logos: full (18 lines), compact (9 lines)
- Documentation:
  - README.md
  - docs/ARCHITECTURE.md
  - docs/ROADMAP.md
  - docs/SECURITY.md
  - docs/VAPP.md
  - docs/GRAPHICAL_RUNTIME.md
  - branding/README.md
- Fastfetch configuration draft
- os-release template
