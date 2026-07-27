# vapp — Standalone Graphical Application Launcher

> **Status**: [PLANNED] — Architecture defined. Implementation begins in Phase 1.

## Overview

`vapp` is Veldra Linux's utility for launching graphical applications directly from
a text TTY without installing a full desktop environment. It manages the complete
lifecycle of a minimal graphical session: seat access, display server, audio, and
desktop portals.

**`vapp` is NOT:**
- A package manager (use `vld` for that)
- A desktop environment
- A window manager
- A replacement for GNOME/KDE/Hyprland

**`vapp` IS:**
- A session launcher that bootstraps minimal graphical infrastructure
- A wrapper that selects the appropriate compositor backend
- A lifecycle manager that cleans up after applications exit

## Usage

### Basic Commands

```bash
# Launch applications
vapp run firefox
vapp run discord
vapp run steam

# Launch with specific backend
vapp run --cage firefox           # Cage kiosk compositor
vapp run --gamescope steam        # Valve's gaming compositor
vapp run --x11 legacy-app         # Xorg fallback
vapp run --fullscreen firefox     # Fullscreen mode

# Explain what would happen
vapp run --explain firefox

# Session management
vapp sessions                     # List active vapp sessions
vapp stop SESSION_ID              # Stop a session
vapp logs SESSION_ID              # View session logs

# System diagnostics
vapp doctor                       # Check system readiness
vapp backend list                 # Show available backends
vapp backend info cage            # Backend details
vapp config show                  # Current configuration

# Application info
vapp list                         # List known graphical apps
vapp info firefox                 # App metadata and compatibility
```

### If Application Is Not Installed

```
$ vapp run firefox

Application "firefox" is not installed.

Install it with:

    vld install firefox
```

`vapp` never installs applications automatically.

## Architecture

### Backend Selection

```
┌─────────────────────────────────────────────────────┐
│                  vapp run <app>                      │
└──────────────────────┬──────────────────────────────┘
                       │
                       ▼
              ┌────────────────┐
              │ Already in DE? │──── YES ──→ existing-session backend
              └───────┬────────┘
                      │ NO
                      ▼
              ┌────────────────┐
              │  Game / Steam? │──── YES ──→ gamescope backend
              └───────┬────────┘
                      │ NO
                      ▼
              ┌────────────────┐
              │ Wayland native │──── YES ──→ cage backend
              │  or XWayland?  │
              └───────┬────────┘
                      │ NO (legacy X11 only)
                      ▼
               xorg/xinit fallback
```

### Backends

| Backend | Use Case | Compositor | Multi-window | XWayland |
|---|---|---|---|---|
| `cage` | Regular apps, browsers, messengers | Cage (wlroots) | Stacked fullscreen | Supported |
| `gamescope` | Games, Steam, Proton | Gamescope (Valve) | Embedded XWayland | Built-in |
| `xorg` | Legacy X11-only apps | Xorg + xinit | Basic | N/A (native X11) |
| `existing` | Already inside a DE | Uses current session | Full support | Depends on DE |

### Session Lifecycle

When `vapp run firefox` is executed from a TTY:

```
1. PRE-FLIGHT
   ├─ Check: running as non-root user
   ├─ Check: seat daemon available (seatd or elogind)
   ├─ Check: application binary exists
   ├─ Check: GPU driver loaded
   └─ Check: required backend compositor installed

2. ENVIRONMENT SETUP
   ├─ Verify XDG_RUNTIME_DIR (/run/user/UID)
   ├─ Set XDG_SESSION_TYPE=wayland
   ├─ Set XDG_CURRENT_DESKTOP=cage
   ├─ Set LIBSEAT_BACKEND=seatd (or logind)
   └─ Set ELECTRON_OZONE_PLATFORM_HINT=auto

3. D-BUS SESSION
   └─ exec dbus-run-session -- (wraps everything below)

4. BACKGROUND SERVICES (started within D-Bus session)
   ├─ pipewire &
   ├─ wireplumber &
   ├─ pipewire-pulse &
   ├─ xdg-desktop-portal &
   ├─ xdg-desktop-portal-wlr &  (if needed)
   └─ xdg-desktop-portal-gtk &  (if needed)

5. COMPOSITOR LAUNCH
   └─ cage -d -- firefox
       (blocks until firefox exits or cage terminates)

6. CLEANUP (triggered by EXIT/INT/TERM trap)
   ├─ Kill all background services
   ├─ Remove session socket files
   ├─ Log session duration and exit code
   └─ Return to TTY
```

### The `--explain` Flag

```
$ vapp run --explain firefox

vapp session plan:
  Application:     firefox
  Binary:          /usr/bin/firefox
  Backend:         cage (auto-selected)
  Reason:          Wayland-native app, no game metadata
  XWayland:        available (for fallback)
  Audio:           PipeWire will be started
  Portals:         xdg-desktop-portal-gtk, xdg-desktop-portal-wlr
  Seat manager:    seatd (/run/seatd.sock)
  Display:         DRM/KMS via libseat
  Session type:    wayland
  Cleanup:         All processes killed on exit
  Known issues:    None for this application
```

## Known Limitations

### Applications That May Not Work Well

| Issue | Affected Apps | Mitigation |
|---|---|---|
| No system tray | Discord, Telegram | Tray features unavailable; core app works |
| No notification daemon | Various | Install `mako` or `dunst` in graphical-runtime |
| Multi-window stacking | GIMP, LibreOffice | Use single-window mode; or install DE |
| Secret service needed | GNOME Keyring apps | Install `gnome-keyring` separately |
| File chooser portal | Electron apps, Flatpak | Portal backend started automatically |
| Desktop-specific services | GNOME Settings, KDE SystemSettings | Install appropriate DE |

### What vapp Cannot Fix

- Anti-cheat systems that block Linux or Proton.
- Applications that hardcode systemd dependencies.
- Applications that require a specific desktop environment's D-Bus services.
- Applications that only provide Windows binaries with no Linux/Proton support.

When an application is known to have issues, `vapp` displays a warning:

```
$ vapp run some-problematic-app

⚠ Warning: "some-problematic-app" has known compatibility issues:
  - Requires system tray (not available in cage backend)
  - Opens multiple windows (will be stacked fullscreen)

Suggestions:
  - Install a full desktop: veldra-desktop install gnome
  - Try a different backend: vapp run --gamescope some-problematic-app

Continue anyway? [y/N]
```

## Configuration

Configuration file: `~/.config/vapp/config.toml`

```toml
[defaults]
backend = "auto"            # auto, cage, gamescope, xorg
start_audio = true          # Start PipeWire automatically
start_portals = true        # Start xdg-desktop-portal
notification_daemon = ""    # Optional: mako, dunst

[cage]
xwayland = true             # Enable XWayland in Cage

[gamescope]
width = 1920
height = 1080
fps_limit = 0               # 0 = unlimited
upscale_filter = "fsr"      # fsr, nis, linear, nearest, pixel

[logging]
directory = "~/.local/share/vapp/logs"
max_sessions = 50           # Keep logs for last N sessions
```

System defaults: `/etc/vapp/config.toml`

## Package Metadata for vapp

Packages can declare graphical application metadata in their `.vldpkg` manifest:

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
categories = ["browser", "internet"]
```

This metadata helps `vapp` make better automatic backend choices.

## Requirements

To use `vapp`, you need `veldra-graphical-runtime` installed:

```bash
vld install veldra-graphical-runtime
```

See [GRAPHICAL_RUNTIME.md](GRAPHICAL_RUNTIME.md) for details.
