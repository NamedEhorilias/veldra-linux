# Veldra Linux Architecture

## 1. Overview
Veldra Linux is an independent, non-systemd Linux distribution designed with a focus on simplicity, desktop compatibility, and performance. Veldra provides a unique set of tools designed to blur the line between a traditional desktop environment and a single-application kiosk, allowing users to launch fully accelerated graphical applications directly from a TTY.

## 2. Design Principles
- **No systemd**: OpenRC is used for process management and initialization, keeping the system modular and simple.
- **Desktop Compatibility First**: The system must fully support complex desktop software such as Steam, Proton, Discord, and Electron applications.
- **Modularity**: Components are chosen for their ability to function independently, allowing minimal single-application graphical sessions without overhead.
- **Modern Defaults**: Using Btrfs, Wayland (via `vapp` and modern compositors), and PipeWire out of the box.

## 3. System Architecture [PLANNED]
```mermaid
graph TD
    Kernel[Linux Kernel] --> Initramfs[mkinitcpio]
    Initramfs --> Init[OpenRC init]
    Init --> Services[System Services]
    Services --> SeatManagement[Seat Management: seatd / elogind]
    SeatManagement --> UserSession[User Session]
    UserSession --> DBus[User D-Bus]
    UserSession --> Audio[PipeWire + WirePlumber]
    UserSession --> DisplayBackend[vapp Backends: Cage/Gamescope/Xorg]
    DisplayBackend --> App[Application]
```

## 4. Technology Stack [PLANNED]

| Component | Choice | Rationale |
| :--- | :--- | :--- |
| **C Library** | glibc (with 32-bit multilib) | Mandatory for Steam, Wine, Proton, NVIDIA drivers, and Electron compatibility. |
| **Init System** | OpenRC | Declarative dependency management, parallel startup, built-in process supervision. |
| **Bootloader** | Limine (primary), GRUB (optional) | Fast, simple configuration, native Btrfs support. |
| **Initramfs** | mkinitcpio | Native non-systemd architecture with shell-based hooks. |
| **Filesystem** | Btrfs (default), ext4 (optional) | Native CoW snapshots for rollback support, transparent zstd compression. |
| **Seat Management**| seatd + elogind | `seatd` for minimal Wayland, `elogind` for DEs. Abstracted via `libseat`. |
| **Audio** | PipeWire + WirePlumber | Runs standalone in user sessions without needing a full DE. |
| **Display Server** | Wayland (primary), Xorg (legacy) | Wayland native backends via `vapp`, with fallback to X11. |

## 5. Init System
**OpenRC** handles the boot process and service supervision. 
- Provides declarative dependency management (`need`, `use`, `before`, `after`, `provide`).
- Parallel service startup is supported.
- `supervise-daemon` is utilized for process supervision.
- Well-integrated with `elogind` for logind API compatibility when using heavy desktop environments (GNOME/KDE/Hyprland).

## 6. Package Management [PLANNED]

### 6.1 Package Manager: `vld`

`vld` is a custom package manager written in Rust. It handles native packages and
integrates with external sources to provide a unified software catalog.

**Core commands:**
```
vld install / remove / update / upgrade / search / info / list / files
vld verify / clean / rollback / history / doctor
vld repo list / enable / disable
vld source build ./recipe
```

**Architecture:**
- Local database: SQLite
- Package resolution: SAT-based dependency solver
- Parallel downloads with resume support
- Transaction journal with rollback (backed by Btrfs snapshots)
- JSON output mode for scripting
- Lock file to prevent concurrent operations

### 6.2 Package Format: `.vldpkg`

Archive structure (tar + zstd):
```
package.vldpkg
├── manifest.toml       # Package metadata
├── files.txt           # Installed file list with BLAKE3 checksums
├── payload.tar.zst     # Actual files to install
├── signature.ed25519   # Detached signature
└── application.toml    # Optional: vapp metadata for graphical apps
```

**manifest.toml example:**
```toml
[package]
name = "firefox"
version = "128.0"
epoch = 0
description = "Mozilla Firefox web browser"
license = "MPL-2.0"
architecture = "x86_64"
maintainer = "Veldra Team"

[dependencies]
runtime = ["glibc", "gtk3", "mesa", "pipewire"]
optional = ["ffmpeg", "hunspell"]

[provides]
virtual = ["web-browser"]

[conflicts]
packages = []
```

**application.toml example (for graphical apps):**
```toml
[application]
graphical = true
preferred_backend = "cage"
wayland = true
xwayland = true
requires_portal = true
requires_audio = true
desktop_required = false
multi_window = false
```

### 6.3 Unified Catalog

`vld search` queries multiple sources:

| Source | Trust Level | Isolation | Examples |
|---|---|---|---|
| `native` | Signed by Veldra | None (system) | firefox, mesa, gcc |
| `flatpak` | Flathub / vendor | bubblewrap sandbox | org.mozilla.firefox |
| `appimage` | Varies | Optional sandbox | Various |
| `nix` | Nixpkgs | Nix store isolation | 80,000+ packages |
| `community` | Community-signed | None (system) | Community ports |

Each result shows source, trust level, signature status, and size.

## 7. vapp — Standalone Graphical Application Launcher [PLANNED]
`vapp` is a core utility (written in Rust) that allows launching graphical applications standalone, without a running Desktop Environment.

### Backends
- **Cage**: Primary backend for single-app kiosk mode (Wayland).
- **Gamescope**: For gaming/Steam environments.
- **Xorg/xinit**: Legacy fallback for X11-only applications.
- **Existing-session**: Can reuse an already running DE session.

### Launch Sequence (from TTY)
1. Validate seat daemon (`seatd` or `elogind`).
2. Ensure `XDG_RUNTIME_DIR` exists.
3. Start D-Bus user session.
4. Start PipeWire and WirePlumber for audio.
5. Start `xdg-desktop-portal` and necessary backend portals.
6. Launch compositor (`cage` or `gamescope`) wrapping the target application.
7. On exit: Clean up all spawned background processes and return to the TTY.

## 8. Desktop Profiles [PLANNED]
Using `veldra-desktop`, users can install and manage full desktop environments as "profiles". These profiles set up the necessary services and seat management configurations to run fully-featured desktops (like GNOME, KDE, or Hyprland) when a standalone `vapp` session is not desired.

## 9. Bootstrap Strategy
Veldra Linux is bootstrapped using a Void Linux glibc seed environment.
- The initial environment provides a no-systemd glibc foundation.
- A 3-stage rebuild process is employed to eliminate all Void Linux seed artifacts and compile the base system from source natively.
- This process is fully documented and serves solely as a temporary bootstrap base.

## 10. Security Model [PLANNED]
Veldra Linux aims to provide a secure base by:
- Leveraging `vapp` to isolate graphical sessions (where applicable).
- Package signatures checking in `vld`.
- Running Wayland natively, preventing X11 keylogging issues.
- Minimizing the attack surface by only starting services that are explicitly required.

## 11. Known Limitations and Technical Debt
- **Multi-window apps**: The `Cage` backend maximizes all windows, which breaks modal dialogs or multi-window programs in a standalone `vapp` session.
- **Electron applications**: Often require special flags to run under Wayland/Cage natively.
- **Desktop Features**: A `vapp` session does not have a system tray, notification daemon, or secret service by default.
- **Flatpak**: Running Flatpak apps in `vapp` requires running portals which can be tricky to manage in a non-DE environment.
- **Technical Debt**: Currently reliant on Void Linux for bootstrapping.

## 12. Comparison with Other Distributions
- **vs. Arch Linux**: Veldra does not use systemd and focuses on independent graphical sessions via `vapp`.
- **vs. Alpine Linux**: Veldra uses glibc rather than musl, ensuring complete compatibility with proprietary software and games (Steam, Discord, etc.).
- **vs. Void Linux**: While Void is used for bootstrapping, Veldra utilizes OpenRC rather than runit, and centers its user experience around `vapp` and modern Wayland tooling out of the box.
- **vs. Artix Linux**: Veldra builds its own package ecosystem and unique kiosk-like application launcher rather than just being a re-spin of Arch without systemd.
