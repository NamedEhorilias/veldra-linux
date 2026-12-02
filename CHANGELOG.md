# Changelog

All notable changes to Veldra Linux will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [1.1.1] - 2026-12-02

### Added
- **Native Upstream MacShell Integration (`bin/veldra-macshell`)**: zero-fork integration with `https://github.com/0-ss/MacShell` via `vld install macshell [--low-power]`, `vld remove macshell`, `vld update macshell`, `vld macshell import <fedora_home>` (with automatic pre-import backup), `vld doctor` MacShell checks, `veldra-install` option `5) Hyprland + MacShell`, and `veldra-hub` Quick App Installer entry.
- **Native Kernel + DKMS AIC8800D80 in `bootstrap/rootfs`**: installed native `linux` (`7.3.6-arch1-2`) + `linux-lts` (`6.18.66-1-lts`) + headers + `dkms` in `bootstrap/rootfs`, built and verified all 3 `aic8800/1.0.0` modules (`aic_load_fw`, `aic8800_fdrv`, `aic_zlp_quirk`) for both kernels with exact `vermagic`, `depends`, `modules.dep`, and `modules.alias` (`a69c:8d80` & `a69c:8d81`), and updated `iso/build-iso.sh` to use the native Veldra kernel instead of host Fedora kernel.
- **Emergency Mid-Rollback Recovery (`veldra-rescue fix-btrfs <dev>`)**: recovers a missing `@` subvolume if power fails mid-rollback while preserving `@home`.
- **Operation Break Veldra Documentation & Regression Suite**: added `SECURITY.md`, `TEST_REPORT.md`, `KNOWN_ISSUES.md`, `PERFORMANCE.md`, and `tests/operation_break_veldra.sh` (14/14 passing).

### Security & Hardening
- Fixed Critical `/tmp/.veldra_bench_$$` predictable temp file symlink vulnerability in `bin/vld` (replaced with `mktemp`).
- Added full systemd sandboxing to `etc/systemd/system/veldra-daemon.service` (`NoNewPrivileges`, `PrivateNetwork`, `PrivateTmp`, `ProtectHome`, `MemoryDenyWriteExecute`, `ReadOnlyPaths=/`, scoped `CapabilityBoundingSet`).
- Stopped `veldra-update` from blindly overwriting compiled ELF binaries from remote git `main`.
- Tightened user home permissions in `veldra-install` to `chmod 700`.
- Protected `quickshell` via `oom_score_adj = -800` in `veldra-daemon` and resolved all `cargo clippy` warnings in `veldra-daemon` to 0.

### Fixed
- **AIC8800D80 Offline Live ISO & Mode-Switch (`1111:1111` -> `a69c:8d80` -> `a69c:8d81`)**: added exact SCSI CBW mode-switch config (`etc/usb_modeswitch.d/1111_1111`), complete udev rules (`99-veldra-aic8800.rules`), bundled `usb_modeswitch` binary, all `aic8800*` firmware directories, and `aic_load_fw.ko*` + `aic8800_fdrv.ko*` kernel modules + `depmod` in `bootstrap/rootfs` and `iso/build-iso.sh`.
- **Safe Memory Guardian (`veldra-daemon`)**: completely removed forced `/proc/sys/vm/drop_caches` eviction (prevents microstutters), added `oom_score_adj` protection for compositors/PipeWire, and restricted emergency termination strictly to huge stateless compiler workers (`cc1`/`cc1plus`/`rustc`/`ld`/`mold`) so browsers, IDEs, editors, and games with unsaved data are never killed.
- **Zero-Conflict Auto-Tuner & Exact State Restore (`veldra-daemon`, `veldra-run`, `veldra-power`)**: `veldra-daemon` now respects `manual_override` and active `gamemoded`, captures exact previous CPU governor and AMDGPU DPM level before entering gaming mode, and restores those exact values on exit. Reduced poll interval to 3000ms and skipped `/proc/<pid>/status` reads during normal pressure.
- **Removed Unsafe/Obsolete GPU Flags**: removed `ppfeaturemask=0xffffffff` and `si_support=1 cik_support=1` from `99-veldra-amdgpu.conf` (prevents 180Hz flicker/hangs on RX 470 Polaris 10) and removed obsolete `RADV_PERFTEST=gpl` (default since Mesa 23.1).
- **Proper Btrfs Subvolume Layout & Atomic `@` Rollback**: `veldra-install` now creates `@`, `@home`, `@snapshots`, and `@var_log` subvolumes, installs fallback `linux-lts` kernel, and installs `etc/grub.d/41_veldra_snapshots` for bootable GRUB snapshot entries. `veldra-snap restore` now performs an atomic `@` subvolume swap on top-level Btrfs (`subvolid=5`), keeping `@home`, `fstab`, `rootflags=subvol=@`, and GRUB intact.
- **Hardened Updates & Package Installs**: removed unsafe `--overwrite="*"` from `vld`, `veldra-install`, and `veldra-update`; added pre-flight `/ ` (>=2GB), `/boot` (>=150MB), and network checks, `bash -n` script validation before install, and post-update kernel/initramfs verification in `veldra-update`.
- Replaced 54MB debug `vapp` binary in `bootstrap/rootfs/usr/bin/vapp` with lean release build.

## [1.1.0] - 2026-12-02

### Added
- `veldra-daemon` & `veldra-ctl` (native compiled Rust system daemon, ~600KB, zero external crate dependencies):
  - **PSI-Driven Memory Guardian (`memguard`)**: monitors `/proc/pressure/memory` and `/proc/meminfo` in real time with 3 graduated tiers (Warning, High, Emergency), proactive cache/slab trim, and strict protection of compositor/audio/system processes so 8 GB RAM desktops never OOM-freeze.
  - **Dynamic AMDGPU & CPU Workload Auto-Tuner**: automatically detects active games (ignoring kernel threads like `oom_reaper`), switches AMD Polaris/RDNA GPUs to `manual` + `3D_FULL_SCREEN` DPM profile and CPU to `performance`, and restores `auto`/`schedutil` on exit.
  - **Live Hardware Telemetry (`veldra-ctl`)**: reports PSI stalls, RAM/ZRAM availability, workload mode, `hwmon` thermal sensors, and safe compiler job count.
- **AIC8800D80 Wi-Fi 6 Subsystem**: `etc/udev/rules.d/99-veldra-aic8800.rules` (automatic USB CD-ROM -> Wi-Fi mode-switch for `a69c:5721/5723/5724`) + `veldra-wifi-aic8800` DKMS provisioner + bundled `aic8800D80` firmware in Live ISO.
- **AMDGPU Polaris (RX 470) Tuning**: `etc/modprobe.d/99-veldra-amdgpu.conf` (`ppfeaturemask=0xffffffff`), `etc/environment.d/99-veldra-amd.conf` (`RADV_PERFTEST=gpl`, 12GB shader cache).
- **RAM-Aware Developer Environment**: `etc/profile.d/99-veldra-dev.sh` (auto-caps `CARGO_BUILD_JOBS`/`MAKEFLAGS` to 6 on 8GB RAM + 12-thread CPUs, auto-enables `mold`/`lld`) + `vld dev` stack installer.
- **Emergency Recovery & Real Btrfs Rollback**: `veldra-snap restore <name>` (stages rollback with automatic `pre-rollback` safety backup) and `veldra-rescue` (`check`, `fix-grub`, `fix-initramfs`, `fix-pacman`).

### Changed
- Upgraded ZRAM sizing in `etc/systemd/zram-generator.conf` to `min(ram, 16384)` (100% of RAM up to 16GB with `zstd`) for 8GB DDR4 systems.
- Tightened `vm.dirty_background_bytes` / `vm.dirty_bytes` to `32MB / 128MB` in `etc/sysctl.d/99-veldra-performance.conf` to prevent SATA SSD write stalls.

## [1.0.2] - 2026-12-02

### Added
- `veldra-firstboot` (`vld setup`): 60-second New PC Autopilot Setup wizard (fastest mirrors, auto CPU/GPU/PipeWire drivers, full Gaming Stack + GE-Proton, Security Shield, Day-1 clean Btrfs snapshot).
- `veldra-run` (`vld run`): Smart Game & App Booster (`veldra-run %command%` in Steam) with automatic GameMode, optional MangoHud (`--hud`), AMD RADV GPL anti-stutter, NVIDIA NVAPI/DLSS/Reflex, FSR, and automatic CPU performance boost (`--perf`).
- `veldra-proton` (`vld proton`): One-command latest GE-Proton downloader and installer directly into native and Flatpak Steam.
- `etc/applications/veldra-hub.desktop`: Native Start Menu desktop launcher for Veldra System Hub on KDE Plasma, GNOME, and XFCE.

## [1.0.1] - 2026-12-02

### Added
- `veldra-hub` (`vld hub`): Interactive System Control Center TUI with live hardware/kernel/TCP/power dashboard, curated App Bundles (Gaming, Browsers, Communication, Creator, Developer), and one-key access to every Veldra tool.
- `veldra-snap` (`vld snap`): Instant Btrfs Copy-on-Write snapshot manager (`create`, `list`, `delete`, `status`) with automatic `pre-update` snapshots and auto-pruning (retains latest 10 automatic snapshots).
- `veldra-power` (`vld power`): Live CPU governor and Energy Performance Preference (EPP) switcher (`performance`, `balanced`, `powersave`, `status`) for AMD and Intel CPUs.
- `veldra-shield` (`vld shield`): One-click Security & Privacy Shield enabling UFW firewall (deny incoming / allow outgoing), DNS-over-TLS (Cloudflare + Quad9), kernel network hardening (`tcp_syncookies`, `rp_filter`, `kptr_restrict`), and optional LAN gaming/KDE Connect ports.
- `veldra-mirrors` (`vld mirrors`): Automatic fastest HTTPS mirror ranker with safe backup & rollback.
- `vld benchmark`: Built-in quick PC benchmark (CPU SHA-256 throughput, 256MB sync storage write speed, and network latency + TCP congestion control check).

### Changed
- Upgraded `vld` to v4.0 (Release 1.0.1) unifying all package and system utilities under a single CLI.
- `veldra-update` now automatically takes a Btrfs `pre-update` snapshot before upgrading and synchronizes all 9 Veldra CLI tools.
- `veldra-install` now pre-installs `ufw` and `reflector`, initializes `/.snapshots` on Btrfs, and introduces `veldra-hub` on first boot.

## [0.2.0] - 2026-12-02

### Added
- `vld drivers`: Automatic CPU microcode (AMD/Intel), GPU Vulkan/VA-API/32-bit driver installer (AMD, NVIDIA with `nvidia-drm.modeset=1`, Intel), PipeWire audio, and Bluetooth setup.
- `vld gaming`: One-command gaming stack (multilib, Steam, GameMode, MangoHud, Gamescope, Wine Staging, Winetricks, 32-bit/64-bit Vulkan).
- `vld list [native|apps]`: Unified installed package summary for native repositories and Flathub apps.
- `vld doctor --fix`: 8-point system diagnostic with automatic self-repair mode (ZRAM, stale DB lock, SSD TRIM, Flathub, GPU/Vulkan, PipeWire, TCP BBR).
- `etc/udev/rules.d/99-veldra-io.rules`: Automatic per-storage I/O scheduler tuning (`none` for NVMe, `mq-deadline` for SATA SSD, `bfq` for HDD).
- Btrfs filesystem option with transparent `zstd:1` compression in `veldra-install`.

### Changed
- Upgraded `etc/sysctl.d/99-veldra-performance.conf`: enabled TCP BBR + `fq`, `vm.max_map_count = 2147483642`, fixed-byte dirty writeback (64MB/256MB) to prevent I/O stalls on high-RAM PCs, `vm.page-cluster = 0` for ZRAM, and disabled `kernel.split_lock_mitigate` + `kernel.nmi_watchdog`.
- Increased ZRAM cap in `etc/systemd/zram-generator.conf` to `min(ram / 2, 16384)` with `zstd`.
- `veldra-update` now refreshes `archlinux-keyring` first, updates Flatpak apps, enables `ParallelDownloads = 10` and `[multilib]`, preserves hardware GRUB flags, syncs Veldra Plymouth watermark into `spinner` fallback, and supports both `mkinitcpio` and `dracut`.
- `veldra-install` now installs CPU microcode, GPU drivers, PipeWire, Flatpak/Flathub, ZRAM, Plymouth BGRT splash, and `fstrim.timer` automatically out of the box.
- `iso/build-iso.sh` now reads version dynamically from `version`.

### Fixed
- Fixed `vld remove` for Flatpak apps by resolving exact installed Application IDs.
- Fixed Fastfetch logo path mismatch across `/etc/fastfetch` and `/usr/share/veldra/fastfetch`.
- Fixed Plymouth BGRT fallback watermark so all users see the Veldra logo instead of stock theme logos.
- Added partition existence validation in `veldra-install` dual-boot mode.

## [Unreleased]

### Added — Phase 6: Desktop Profiles (2026-08-03)
- `packages/profile-hyprland` — Hyprland Wayland compositor desktop profile
- `packages/profile-kde` — KDE Plasma Wayland desktop profile (non-systemd / OpenRC)
- `packages/profile-gnome` — GNOME Shell Wayland desktop profile (elogind support)
- `veldra-desktop` — Desktop profile switcher utility (`list`, `set`, `start`, `info`)

### Added — Phase 7: Repository Infrastructure (2026-08-03)
- `/etc/vld/repos.conf` — Multi-repository mirror index configuration (Core & Community repos)
- `vld source build` — Integrated package compiler for `.vldpkg` archives

### Added — Phase 8: Documentation & Developer Guides (2026-08-03)
- `docs/DEVELOPER_GUIDE.md` — Comprehensive developer & contributor manual
- End-to-end testing suite for vapp and vld (73 passing tests)

### Added — Phase 4: Live ISO (2026-08-03)
- `iso/build-iso.sh` — reproducible Live ISO build script:
  - Generates hybrid BIOS/UEFI bootable ISO (`veldra-0.1.0-live-amd64.iso`, ~816MB)
  - Packages kernel, compressed ZSTD squashfs rootfs (`/live/veldra.sfs`), and custom initramfs
  - BIOS boot via ISOLINUX (`isolinux.bin`)
  - UEFI boot via GRUB (`BOOTX64.EFI` + FAT12 `efi.img`)
- `iso/init` — standalone initramfs PID 1 script:
  - Loads kernel modules (`loop`, `squashfs`, `overlay`, `isofs`, `sr_mod`, `virtio`)
  - Discovers media by label (`VELDRA_LIVE`), mounts squashfs + OverlayFS (`tmpfs` upper)
  - Performs `switch_root` to `/sbin/init` (OpenRC)
- `iso/veldra-install` — CLI text installer:
  - GPT disk layout with 512MB EFI System Partition + Btrfs root
  - Btrfs subvolumes setup (`@`, `@home`, `@snapshots`, `@var_log`)
  - Copies live system to disk and generates `/etc/fstab` with UUIDs
- `iso/test-qemu.sh` — QEMU script for testing ISO in UEFI or BIOS mode
- `docs/ISO.md` — Live ISO architecture, layout, boot flow, and testing specifications

### Added — Phase 2: Package Manager Foundation (2026-07-27)
- `vld` package manager in Rust (`.vldpkg` format, SQLite DB, BLAKE3 checksums)
- Commands: `install`, `remove`, `list`, `files`, `owner`, `verify`, `info`, `search`, `doctor`
- `packages/hello-veldra` — test package definition and binary
- 31 passing unit and integration tests for `vld`

- `bootstrap/setup-rootfs.sh` — reproducible script: downloads Gentoo stage3 OpenRC,
  verifies SHA256, extracts, strips all Gentoo branding, applies Veldra identity
- `bootstrap/enter-chroot.sh` — interactive chroot entry with bind-mounts (requires sudo)
- `bootstrap/test-rootfs.sh` — rootless smoke test (20 checks) via `unshare -r`
- `bootstrap/.gitignore` — excludes rootfs/ and stage3/ (build artifacts, ~1.5 GB)
- Rootfs configuration applied:
  - `/etc/os-release`: Veldra Linux 0.1.0
  - `/etc/hostname`: veldra
  - `/etc/fstab`, `/etc/hosts`, `/etc/locale.conf`, `/etc/timezone`
  - OpenRC: removed systemd shims, enabled net.lo + dhcpcd + sshd in default runlevel
  - `/etc/doas.conf`: wheel group has nopass doas access
  - `/etc/profile.d/veldra.sh`: Veldra shell prompt and greeting
  - `/etc/motd`: Veldra MOTD
  - Users: root (password: veldra, dev-only) + veldra:1000 (wheel)
  - vld and vapp binaries installed to `/usr/bin/`
  - libgcc_s.so.1 symlinked in `/lib64/` for Rust binary deps
  - Fastfetch config installed to `/usr/share/veldra/fastfetch/`
- Smoke test results (all 20/20 passed):
  - vld 0.1.0 and vapp 0.1.0 run from rootfs
  - Full vld lifecycle: install → list → files → owner → verify → remove
  - Veldra identity in os-release and hostname
  - Users and wheel group correctly configured
- Bootstrap base: Gentoo stage3-amd64-openrc-20260726T160854Z (SHA256 verified)
  Documented as temporary bootstrap only — not Gentoo, no Gentoo branding in rootfs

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
