# Veldra Linux — Recipe Format

> **Status**: [PLANNED] — Format specified. Implementation in Phase 2 (`vld-build`).

## Overview

A Veldra recipe is a TOML file that describes how to build a package from source.
Recipes live in the `recipes/` directory of the monorepo and are the source of truth
for all native Veldra packages.

One recipe produces one or more `.vldpkg` files (split packages share one recipe).

## File Layout

```
recipes/
└── firefox/
    ├── recipe.toml          Main recipe file
    ├── patches/             Optional: patches applied before build
    │   └── 0001-fix-...patch
    └── files/               Optional: extra files included in the package
        └── veldra-prefs.js
```

## `recipe.toml`

### `[meta]` — Package Identity

```toml
[meta]
name = "firefox"
version = "128.0"
epoch = 0
description = "Mozilla Firefox web browser"
license = "MPL-2.0"
homepage = "https://www.mozilla.org/firefox/"
maintainer = "Veldra Team <packages@veldra.org>"
```

### `[source]` — Where to Fetch the Source

```toml
[source]
url = "https://archive.mozilla.org/pub/firefox/releases/128.0/source/firefox-128.0.source.tar.xz"
sha256 = "abc123..."      # Required: SHA-256 of the downloaded archive
# sha512 = "..."          # Optional: additional verification
# git = "https://..."     # Alternative: git source (use tag or commit)
# tag = "v128.0"
# commit = "abcdef1234..."
```

Only `url+sha256` or `git+commit` is accepted. Floating `git+branch` is not allowed
for stable packages (accepted only in `edge` or `git`-suffixed packages).

### `[build]` — Build Instructions

```toml
[build]
# Build dependencies (installed into the build sandbox, not into the package)
depends = ["cargo>=1.78", "clang", "python3", "nodejs>=20"]

# Environment variables set during the build
env = { CARGO_PROFILE_RELEASE_LTO = "thin" }

# Shell script executed inside the build sandbox
script = """
./configure \
  --prefix=/usr \
  --disable-updater \
  --enable-release

make -j$(nproc)
"""

# If the project uses a well-known build system, use a preset instead:
# preset = "meson"     # runs meson setup + ninja
# preset = "cmake"     # runs cmake + make
# preset = "cargo"     # runs cargo build --release
# preset = "autotools" # runs ./configure + make
```

### `[install]` — What to Install

```toml
[install]
# Shell script to install files into $DESTDIR
script = """
make DESTDIR="$DESTDIR" install
install -Dm644 veldra-prefs.js "$DESTDIR/usr/lib/firefox/defaults/preferences/veldra.js"
"""
```

`$DESTDIR` is always set to a temporary staging directory. `vld-build` then
packages its contents into the `.vldpkg` archive.

### `[package]` — Runtime Package Definition

For single-output recipes, `[package]` defines the package as installed:

```toml
[package]
depends = ["glibc>=2.38", "gtk3>=3.24", "mesa", "pipewire"]
optional_depends = ["ffmpeg", "hunspell"]
provides = ["web-browser"]
conflicts = []
```

### Split Packages

For recipes that produce multiple packages from one source tree, use
`[[packages]]` (array of tables):

```toml
[[packages]]
name = "mesa"
description = "OpenGL and Vulkan implementation"
depends = ["libdrm", "llvm-libs", "wayland"]
install_files = [
    "/usr/lib/libGL.so*",
    "/usr/lib/libEGL.so*",
    "/usr/lib/libvulkan_radeon.so",
    "/usr/lib/libvulkan_intel.so",
    "/usr/lib/dri/",
]

[[packages]]
name = "mesa-devel"
description = "Mesa development headers"
depends = ["mesa"]
install_files = [
    "/usr/include/GL/",
    "/usr/include/EGL/",
    "/usr/lib/pkgconfig/gl.pc",
    "/usr/lib/pkgconfig/egl.pc",
]
```

### Graphical Application Metadata

If the package installs a graphical application, include the `[application]` section.
This is consumed by `vapp` for backend selection.

```toml
[application]
graphical = true
preferred_backend = "cage"
wayland = true
xwayland = true
requires_portal = true
requires_audio = true
multi_window = false
desktop_required = false
categories = ["browser", "internet"]
is_electron = false
```

### Optional: Patches

Patches listed here are applied with `patch -p1` in order before the build starts.

```toml
[patches]
files = [
    "patches/0001-disable-auto-update.patch",
    "patches/0002-veldra-default-prefs.patch",
]
```

### Optional: Install Scripts

Install scripts run as root in a restricted namespace. They should be avoided
when possible. Prefer placing files in the correct location during `[install]`.

```toml
[scripts]
# All scripts are optional. Empty string = not run.
pre_install = ""
post_install = """
# Register icon cache
gtk-update-icon-cache /usr/share/icons/hicolor/ 2>/dev/null || true
"""
pre_remove = ""
post_remove = """
gtk-update-icon-cache /usr/share/icons/hicolor/ 2>/dev/null || true
"""
```

Scripts that try to:
- Access the network
- Write outside `/usr`, `/etc`, `/var`
- Run other package managers
- Start services (use `vsvc enable` hooks instead)

...will fail because `vld-build` uses a restricted namespace for installs.

## Full Example: `hello-veldra`

```
recipes/hello-veldra/
├── recipe.toml
└── files/
    └── hello-veldra.sh
```

```toml
# recipes/hello-veldra/recipe.toml

[meta]
name = "hello-veldra"
version = "0.1.0"
epoch = 0
description = "Test package for Veldra Linux"
license = "MIT"
homepage = "https://veldra.org"
maintainer = "Veldra Team <packages@veldra.org>"

[source]
# No upstream source — local files only
local = true

[build]
depends = []
script = ""   # Nothing to compile

[install]
script = """
install -Dm755 "$RECIPE_DIR/files/hello-veldra.sh" "$DESTDIR/usr/bin/hello-veldra"
"""

[package]
depends = ["bash"]
provides = []
conflicts = []
```

## Building a Recipe

```bash
# Build in a sandbox (no network by default)
vld-build ./recipes/hello-veldra/recipe.toml

# Build with network access (for packages that download during build)
vld-build --network ./recipes/firefox/recipe.toml

# Build and install immediately into the live system
vld-build --install ./recipes/hello-veldra/recipe.toml

# Dry-run: resolve deps and show what would be built
vld-build --dry-run ./recipes/firefox/recipe.toml
```

Output: `./hello-veldra-0.1.0-x86_64.vldpkg`

## Recipe Validation

```bash
vld-build --lint ./recipes/firefox/recipe.toml
```

Checks:
- Required fields present
- URL reachable and checksum matches
- No floating git branches in stable recipes
- Dependencies exist in the repository
- Install scripts don't reference forbidden paths
- SPDX license identifier is valid

## Naming Conventions

| Convention | Example |
|---|---|
| Recipe directory matches package name | `recipes/firefox/` → package `firefox` |
| Version matches upstream exactly | `version = "128.0"` not `"128"` |
| Use `-devel` suffix for headers | `mesa-devel` |
| Use `-libs` for shared libs split out | `mesa-libs` |
| Use `-docs` for documentation | `python-docs` |
| `lib32-` prefix for multilib | `lib32-glibc` |

## Repository Layout

```
recipes/
├── base/                   Core system packages (kernel, glibc, OpenRC, etc.)
├── graphical/              Graphics stack (Mesa, Wayland, cage, etc.)
├── desktop/                Desktop profiles (GNOME, KDE, Hyprland)
├── apps/                   User applications (Firefox, Discord, etc.)
├── tools/                  System tools (vld, vapp, vsvc, etc.)
├── community/              Community-maintained packages
└── testing/                Packages in the testing repository
```
