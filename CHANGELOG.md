# Changelog

All notable changes to Veldra Linux will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added — Phase 1: vapp Prototype (2026-07-27)
- Rust workspace (`Cargo.toml`, `Cargo.lock`)
- `vapp` CLI implementation:
  - `run` — launch graphical apps from TTY or existing session
  - `run --explain` — show session plan without launching
  - `run --cage / --gamescope / --x11 / --windowed / --wayland` — backend flags
  - `doctor` — system readiness diagnostics
  - `sessions` — list active sessions
  - `logs SESSION_ID` — view session logs
  - `stop SESSION_ID` — terminate a session
  - `backend list / info` — compositor backend info
  - `config show` — display current configuration
- Backend auto-selection: cage → gamescope → xorg → existing-session
- Seat manager pre-flight check (fails with `NoSeatManager` before TTY launch)
- Session lifecycle: D-Bus wrapping, PipeWire startup, portal startup, cleanup trap
- Per-session log files in `~/.local/share/vapp/sessions/`
- Session tracking in `$XDG_RUNTIME_DIR/vapp/`
- TOML configuration: user `~/.config/vapp/config.toml` and system `/etc/vapp/config.toml`
- 16 unit tests (config, backends, environment, session)
- 26 CLI integration tests (assert_cmd)
- All 42 tests passing, 0 Clippy warnings
- Added documentation:
  - `docs/BOOTSTRAP.md` — Void Linux seed, 3-stage rebuild strategy
  - `docs/PACKAGE_FORMAT.md` — `.vldpkg` archive format specification
  - `docs/RECIPE_FORMAT.md` — build recipe TOML format
  - `docs/INSTALLATION.md` — step-by-step installation guide
  - `docs/DESKTOP_PROFILES.md` — desktop profile architecture and available profiles
  - `docs/CONTRIBUTING.md` — contributor guide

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
