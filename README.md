# Veldra Linux

**A fast, modular, transparent Linux distribution without systemd.**

> ⚠️ **Status: Early Development (Phase 0 — Architecture)**
> This project is in its initial design phase. No bootable images, packages,
> or working tools exist yet. Everything documented here represents planned
> architecture and design decisions.

## What is Veldra?

Veldra Linux is an independent Linux distribution that aims to combine:

- The **transparency** of Arch Linux
- The **usability** of Fedora
- The **minimalism** of Void Linux
- The **flexibility** of Gentoo
- A **unique application launch model** for running GUI apps without a desktop

Veldra is **not** a theme, not a renamed existing distribution, and not a set of
shell scripts pretending to be an OS.

## Key Feature: Graphical Apps Without a Desktop

Veldra's signature feature is `vapp` — a tool that launches graphical applications
directly from a text TTY by bootstrapping a minimal graphical session:

```bash
# Boot to TTY, log in, then:
vapp run firefox        # Launches Firefox in a minimal Wayland session
vapp run discord        # Same for Discord
vapp run steam          # Uses Gamescope for gaming
```

Behind the scenes, `vapp` starts only what's needed: a Wayland compositor (Cage),
audio (PipeWire), and desktop portals. When you close the app, you're back in your TTY.

You can still install a full desktop if you want:

```bash
veldra-desktop install gnome
veldra-desktop install kde
veldra-desktop install hyprland
```

## Technology Stack

| Component | Choice | Rationale |
|---|---|---|
| Init system | OpenRC | Best desktop compatibility without systemd |
| C library | glibc | Required for Steam, Wine, Discord, NVIDIA |
| Filesystem | Btrfs (default) | Snapshots for rollback support |
| Bootloader | Limine | Simple config, fast boot, Btrfs support |
| initramfs | mkinitcpio | Lightweight, systemd-free |
| Package format | .vldpkg | Archive-based, TOML metadata, signed |
| Package manager | vld (Rust) | Native, with Flatpak/AppImage integration |
| Audio | PipeWire | Works standalone without DE |
| Display | Wayland + Cage/Gamescope | Minimal compositor backends |
| Bootstrap | Void Linux glibc seed | Temporary, gradually replaced |

## Core Tools

| Tool | Purpose |
|---|---|
| `vld` | Package manager |
| `vsvc` | Service management (OpenRC frontend) |
| `vapp` | Launch graphical apps from TTY |
| `veldra-desktop` | Install/manage desktop profiles |
| `veldra-install` | System installation |
| `veldra-disk` | Disk preparation |
| `veldra-net` | Network setup (live environment) |
| `veldra-config` | System configuration |
| `veldra-user` | User management |
| `veldra-boot` | Bootloader setup |

## Installation (Planned)

```bash
veldra-net connect                    # Connect to network
veldra-disk prepare /dev/nvme0n1      # Partition disk
veldra-install /mnt                   # Install base system
veldra-config /mnt                    # Configure system
veldra-user create /mnt               # Create user
veldra-boot install /mnt              # Install bootloader
reboot
```

## Project Structure

```
veldra/
├── branding/          # Logo, ASCII art, wallpapers
├── docs/              # Architecture, roadmap, guides
├── fastfetch/         # Fastfetch config and integration
├── vld/               # Package manager (Rust) [PLANNED]
├── vapp/              # Application launcher (Rust) [PLANNED]
├── vsvc/              # Service management [PLANNED]
├── installer/         # Installation tools [PLANNED]
├── packages/          # Package recipes [PLANNED]
├── iso/               # ISO build scripts [PLANNED]
└── ci/                # CI/CD pipelines [PLANNED]
```

## Documentation

- [Architecture](docs/ARCHITECTURE.md) — System design and technical decisions
- [Roadmap](docs/ROADMAP.md) — Development phases and timeline
- [vapp](docs/VAPP.md) — Graphical application launcher
- [Graphical Runtime](docs/GRAPHICAL_RUNTIME.md) — Minimal graphics stack
- [Security](docs/SECURITY.md) — Security model and policies
- [Branding](branding/README.md) — Logo and visual identity

## Honest Disclaimers

- **No bootable ISO exists yet.** This is Phase 0.
- **The bootstrap uses Void Linux** as a temporary base. This is documented.
- **One developer + AI** cannot maintain 200,000 packages. We rely on Flatpak,
  AppImage, and community contributions for breadth.
- **Not all apps work perfectly without a DE.** `vapp` documents limitations honestly.
- **Roblox is not officially supported on Linux.** We do not provide unofficial
  workarounds in the base system.

## License

Core system tools: MIT or Apache-2.0 (TBD)
Branding assets: © Veldra Linux Project

---

*Veldra Linux — sharp, modular, honest.*
