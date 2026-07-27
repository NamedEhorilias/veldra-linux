# Veldra Graphical Runtime

> **Status**: [PLANNED] — Package list defined. Not yet built or packaged.

## Overview

`veldra-graphical-runtime` is a meta-package that installs the minimum components
required to run graphical applications from a TTY using `vapp`. It is **not** a
desktop environment.

## What It Includes

### Display Server & Compositor

| Package | Purpose |
|---|---|
| wayland | Wayland protocol libraries |
| wayland-protocols | Standard Wayland protocol extensions |
| cage | Kiosk Wayland compositor (wlroots-based) |
| xwayland | X11 compatibility layer for Wayland |
| xorg-server | Xorg fallback server (minimal) |
| xorg-xinit | xinit for Xorg fallback sessions |

### GPU & Graphics

| Package | Purpose |
|---|---|
| mesa | OpenGL, Vulkan, EGL implementation |
| mesa-dri-drivers | GPU-specific DRI drivers (Intel, AMD) |
| vulkan-loader | Vulkan ICD loader |
| vulkan-intel | Intel Vulkan driver |
| vulkan-radeon | AMD RADV Vulkan driver |
| libva | Video acceleration API |
| libva-mesa-driver | VA-API Mesa backend |

### Input & Seat Management

| Package | Purpose |
|---|---|
| libinput | Input device handling |
| libseat | Seat management abstraction |
| seatd | Minimal seat management daemon |
| elogind | Standalone logind (session/seat tracking) |

### Audio

| Package | Purpose |
|---|---|
| pipewire | Media server (audio/video) |
| wireplumber | PipeWire session manager |
| pipewire-pulse | PulseAudio compatibility |
| pipewire-alsa | ALSA compatibility |

### IPC & Services

| Package | Purpose |
|---|---|
| dbus | Inter-process communication |
| xdg-desktop-portal | Desktop integration portal |
| xdg-desktop-portal-gtk | GTK portal backend (file choosers, etc.) |
| xdg-desktop-portal-wlr | wlroots portal backend (screenshots) |

### Fonts & Rendering

| Package | Purpose |
|---|---|
| fontconfig | Font configuration |
| freetype2 | Font rendering |
| noto-fonts | Base Unicode font coverage |
| noto-fonts-cjk | CJK font support |
| noto-fonts-emoji | Emoji support |

### Toolkit Runtime

| Package | Purpose |
|---|---|
| gtk3 | GTK 3 runtime libraries |
| gtk4 | GTK 4 runtime libraries |
| qt6-base | Qt 6 runtime libraries |
| qt6-wayland | Qt 6 Wayland integration |

### Session Support

| Package | Purpose |
|---|---|
| pam | Pluggable Authentication Modules |
| pam_rundir | Creates XDG_RUNTIME_DIR via PAM |

## What It Does NOT Include

- ❌ GNOME Shell, Mutter
- ❌ KDE Plasma, KWin
- ❌ Hyprland, Sway
- ❌ Panels, taskbars, docks
- ❌ Application launchers (rofi, wofi)
- ❌ File managers (Nautilus, Dolphin, Thunar)
- ❌ Full desktop environments of any kind
- ❌ Display managers (GDM, SDDM, LightDM)
- ❌ Wallpaper tools
- ❌ Login screen themes

## Installation

```bash
vld install veldra-graphical-runtime
```

After installation:

```bash
# Ensure seatd is running
vsvc enable seatd
vsvc start seatd

# Add your user to the seat group (if using seatd)
usermod -a -G seat $USER

# Now you can launch graphical apps from TTY
vapp run firefox
```

## Optional Additions

### Gamescope (for gaming)

```bash
vld install gamescope
```

### Notification Daemon

```bash
vld install mako        # Wayland-native notification daemon
# or
vld install dunst       # X11/Wayland notification daemon
```

### Secret Service

```bash
vld install gnome-keyring    # For apps needing secret storage
```

### Screen Locker

```bash
vld install swaylock         # Screen locker for Wayland
```

## NVIDIA Support [PLANNED]

NVIDIA GPU support requires proprietary drivers:

```bash
vld install nvidia-drivers
```

The graphical runtime architecture supports NVIDIA through:
- EGLStreams or GBM (depending on driver version)
- Vulkan via `vulkan-nvidia`
- XWayland with NVIDIA acceleration

> **Note**: NVIDIA support on Wayland without a full DE has known issues.
> Cage and Gamescope have varying levels of NVIDIA compatibility.
> This will be documented as testing progresses.

## Disk Space

Estimated installed size of `veldra-graphical-runtime`:

| Component Group | Approximate Size |
|---|---|
| Mesa + Vulkan | ~150 MB |
| Wayland + Cage + XWayland | ~30 MB |
| PipeWire + WirePlumber | ~20 MB |
| Fonts (Noto) | ~200 MB |
| GTK3/4 + Qt6 runtime | ~250 MB |
| Other (libinput, seatd, portals, etc.) | ~50 MB |
| **Total** | **~700 MB** |

These are rough estimates. Actual sizes depend on build configuration and
compression settings.
