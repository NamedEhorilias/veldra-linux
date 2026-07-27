# Veldra Linux — Desktop Profiles

> **Status**: [PLANNED] — Desktop profile tooling (`veldra-desktop`) is not yet
> implemented. This document describes the intended architecture and available profiles.
> Implementation begins in Phase 6.

## Overview

Veldra Linux ships without a desktop environment by default. After installing the
base system, users can choose to install one or more desktop profiles using the
`veldra-desktop` tool.

A **desktop profile** is a curated, tested set of packages that together form a
complete desktop environment on Veldra Linux — configured to work without systemd.

`veldra-desktop` is a thin wrapper over `vld`. It does not implement its own package
management — it delegates entirely to `vld install`, `vld remove`, etc.

## Usage

```bash
# List available profiles
veldra-desktop list

# Show details about a profile
veldra-desktop info gnome
veldra-desktop info kde

# Install a profile
veldra-desktop install gnome
veldra-desktop install kde
veldra-desktop install hyprland

# Show status of installed profiles
veldra-desktop status

# Remove a profile
veldra-desktop remove gnome
```

### Before Installing

`veldra-desktop install gnome` shows a summary before doing anything:

```
Profile: veldra-desktop-gnome
━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Packages to install:  87
Download size:        412 MB
Installed size:       1.8 GB
Display manager:      GDM
Services enabled:     gdm, bluetooth, NetworkManager-dispatcher

Additional applications:
  - GNOME Files (Nautilus)
  - GNOME Terminal
  - GNOME Text Editor
  - GNOME Calculator
  - Eog (image viewer)

Potential conflicts:
  None detected.

Continue? [y/N]
```

## Prerequisite: Graphical Runtime

All desktop profiles require `veldra-graphical-runtime`. If not installed,
`veldra-desktop install` will offer to install it automatically.

```bash
vld install veldra-graphical-runtime
```

## Available Profiles

### `veldra-desktop-gnome`

| Property | Value |
|---|---|
| Compositor | Mutter (Wayland) |
| Display Manager | GDM |
| Status | [PLANNED] |

**Includes:**
- GNOME Shell
- Mutter (Wayland compositor)
- GDM display manager
- GNOME Settings
- GNOME Files (Nautilus)
- GNOME Terminal
- GNOME Text Editor
- PipeWire + WirePlumber (audio)
- NetworkManager GNOME applet
- Bluetooth integration (BlueZ + GNOME Bluetooth)
- xdg-desktop-portal-gnome

**Known non-systemd considerations:**
- GNOME uses `elogind` as its logind implementation — no systemd needed
- `gnome-session` needs elogind for seat/session management
- Some GNOME services (gnome-keyring, evolution-data-server) work standalone
- Tracker (file indexer) works without systemd service activation

**Install:**
```bash
veldra-desktop install gnome
```

---

### `veldra-desktop-kde`

| Property | Value |
|---|---|
| Compositor | KWin (Wayland) |
| Display Manager | SDDM |
| Status | [PLANNED] |

**Includes:**
- KDE Plasma Desktop
- KWin (Wayland compositor + window manager)
- SDDM display manager
- Dolphin file manager
- Konsole terminal
- KDE System Settings
- PipeWire + WirePlumber
- NetworkManager with Plasma NM applet
- Bluetooth (BlueZ + Bluedevil)
- xdg-desktop-portal-kde

**Known non-systemd considerations:**
- KDE Plasma supports elogind instead of systemd-logind
- `sddm` requires elogind for session management
- PAM session setup must provide XDG_RUNTIME_DIR (via pam_rundir or elogind-pam)

**Install:**
```bash
veldra-desktop install kde
```

---

### `veldra-desktop-hyprland`

| Property | Value |
|---|---|
| Compositor | Hyprland (Wayland) |
| Display Manager | greetd + tuigreet |
| Status | [PLANNED] |

**Includes:**
- Hyprland compositor
- greetd + tuigreet (minimal display manager)
- Waybar (status bar)
- Mako (notification daemon)
- Wofi (application launcher)
- Foot (terminal)
- Thunar (file manager) — optional
- grim + slurp (screenshot tools)
- cliphist (clipboard manager)
- swayidle + swaylock (idle/lock)
- xdg-desktop-portal-hyprland
- PipeWire + WirePlumber

**Default configuration:**
Veldra provides a minimal working Hyprland config in `/etc/hyprland/`.
It is copied to `~/.config/hypr/` on first login.

The default config:
- Sets up basic keybindings (Super+Return = terminal, Super+D = launcher)
- Enables a clean single-monitor layout
- Uses Waybar with a minimal bar
- No animations, no gradients, no neon effects by default

Users are expected to customise `~/.config/hypr/hyprland.conf` themselves.

**Known non-systemd considerations:**
- Hyprland works without systemd using greetd for session startup
- greetd provides PAM session setup (XDG_RUNTIME_DIR via pam_rundir)
- User services (PipeWire, WirePlumber) are started via Hyprland `exec-once`

**Install:**
```bash
veldra-desktop install hyprland
```

---

### `veldra-desktop-xfce`

| Property | Value |
|---|---|
| Compositor | Xfwm4 (X11) or xfce4 on Wayland (experimental) |
| Display Manager | LightDM |
| Status | [PLANNED — Phase 6+] |

XFCE is a lightweight, traditional desktop environment. It primarily runs on X11,
with experimental Wayland support via `Xwayland`.

---

### `veldra-desktop-sway`

| Property | Value |
|---|---|
| Compositor | Sway (Wayland, i3-compatible) |
| Display Manager | greetd |
| Status | [PLANNED — Phase 6+] |

Sway is a tiling Wayland compositor with an i3-compatible configuration.

---

### `veldra-desktop-cosmic`

| Property | Value |
|---|---|
| Compositor | COSMIC (Wayland) |
| Display Manager | cosmic-greeter |
| Status | [PLANNED — Phase 6+] |

System76's COSMIC desktop environment.

---

## Installing Multiple Desktops

Multiple desktop profiles can be installed simultaneously:

```bash
veldra-desktop install gnome
veldra-desktop install kde
```

However, only one **display manager** can be active at a time. `veldra-desktop install`
will warn if another display manager is already enabled and ask which to use.

```
⚠ Another display manager (GDM) is already enabled.
  Installing KDE requires a display manager.
  Options:
    1. Keep GDM (GNOME will manage login; KDE session selectable from login screen)
    2. Switch to SDDM (KDE's display manager)
    3. Don't change display manager
  Choose [1/2/3]:
```

At the login screen, users can select their session (GNOME, KDE Plasma, etc.)
from a session picker.

## Removing a Desktop Profile

```bash
veldra-desktop remove gnome
```

Removal:
- Removes profile packages that are not required by other installed profiles
- **Does not delete user configuration** in `~/.config/`, `~/.local/`, or `~/.gnome/`
- Disables the profile's display manager service (if no other profile needs it)
- Does not touch `veldra-graphical-runtime` (shared between profiles)

```
Profile: veldra-desktop-gnome
━━━━━━━━━━━━━━━━━━━━━━━━━━━━

Packages to remove: 72
(15 packages are kept — required by veldra-graphical-runtime or kde profile)
Display manager: GDM will be disabled.

User configuration in /home will NOT be removed.

Continue? [y/N]
```

## The `veldra-desktop` Tool Is Just a Wrapper

`veldra-desktop` does not implement any package management logic. All it does is:

1. Resolve the metapackage name (`gnome` → `veldra-desktop-gnome`)
2. Call `vld install veldra-desktop-gnome`
3. Show a pre/post summary
4. Manage display manager service activation via `vsvc`

You can always bypass it:

```bash
# These are equivalent:
veldra-desktop install gnome
vld install veldra-desktop-gnome
```

## Non-systemd Desktop Support: Current Status

Desktop environments designed with systemd in mind require extra work to run
without it. Here is the honest current status:

| Desktop | Wayland | elogind | Without systemd | Status |
|---|---|---|---|---|
| GNOME | ✓ | Required | Works with patches | [PLANNED] |
| KDE Plasma | ✓ | Required | Works (better supported) | [PLANNED] |
| Hyprland | ✓ | Optional | Works (greetd) | [PLANNED] |
| Sway | ✓ | Optional | Works well | [PLANNED] |
| XFCE | X11/experimental Wayland | Optional | Works well | [PLANNED] |
| COSMIC | ✓ | TBD | Under investigation | [PLANNED Phase 6+] |

GNOME and KDE require the most work because they assume systemd for certain
features (D-Bus service activation, user service management). Veldra uses
elogind to satisfy the logind API, and OpenRC for service management.

Specific known issues will be documented in each profile's page when implementation begins.
