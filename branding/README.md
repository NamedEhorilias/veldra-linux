# Veldra Linux — Branding Assets

This directory contains all official visual identity assets for Veldra Linux.

## Directory Structure

```
branding/
├── logo/
│   ├── veldra-logo-source.png      # Original reference logo (raster)
│   ├── veldra-logo-black.svg       # Black fill on transparent background
│   ├── veldra-logo-white.svg       # White fill for dark backgrounds
│   ├── veldra-logo-symbolic.svg    # Uses currentColor for CSS/GTK recoloring
│   └── veldra-logo-small.svg       # Simplified for 16-64px sizes
├── fastfetch/
│   ├── veldra-ascii.txt            # Full ASCII logo (~18 lines)
│   └── veldra-ascii-small.txt      # Compact ASCII logo (~9 lines)
├── boot/                           # Boot screen assets (future)
├── icons/                          # Desktop icons and hicolor icons (future)
├── wallpapers/                     # Default wallpapers (future)
└── README.md                       # This file
```

## Logo Description

The Veldra logo is a sharp, geometric triangular silhouette with layered diagonal
cuts running through the body. It evokes:

- A mountain peak or crystal shard
- Layered geological strata or fault lines
- A wing or blade

### Properties

| Property | Value |
|---|---|
| Shape | Triangular, sharp edges |
| Layers | Multiple diagonal slash cuts |
| Text | None |
| Letters | None |
| Mascot | None |
| Gradients | None |
| Glow effects | None |
| 3D effects | None |
| Color base | Monochrome |
| Small size | Recognizable at 16px |
| ASCII conversion | Supported |
| Recolorable | Yes (via `currentColor` in SVG) |

## Usage Guidelines

- **Do not** modify the official silhouette without explicit approval.
- **Do not** add text, gradients, glow, or 3D effects to the logo.
- **Do not** embed the PNG inside an SVG container.
- **Do not** perform low-quality automatic tracing.
- Use the `symbolic.svg` variant for GTK icon themes and panel icons.
- Use the `small.svg` variant for favicons and notification area icons.
- Colors may be applied through `currentColor` CSS inheritance.
- Both light and dark backgrounds should display the logo cleanly.

## Color Palette

Primary brand colors for Veldra Linux:

| Role | Hex | Description |
|---|---|---|
| Primary | `#2a2a2a` | Near-black (logo default) |
| Background Light | `#f5f5f5` | Light theme background |
| Background Dark | `#1a1a1a` | Dark theme background |
| Accent | `#5eb3d4` | Subtle cool cyan accent |
| Text Primary | `#e0e0e0` | Light text on dark |
| Text Secondary | `#888888` | Muted secondary text |

## Licenses

The Veldra logo and branding assets are © Veldra Linux Project.
Usage in forks or derivatives requires attribution.
