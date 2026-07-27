# Veldra Package Format — `.vldpkg`

> **Status**: [PLANNED] — Format specified. Implementation begins in Phase 2.

## Overview

`.vldpkg` is the native binary package format for Veldra Linux. The format is designed to be simple, auditable, and secure. It does not invent an unnecessary binary encoding: it is a `tar.zst` archive with a well-defined directory layout and metadata files.

## Archive Structure

```
package.vldpkg          (tar + zstd compressed archive)
├── manifest.toml       Package identity, dependencies, provides, conflicts
├── files.txt           Installed file list with BLAKE3 checksums
├── payload.tar.zst     Actual files to install (paths relative to /)
├── signature.ed25519   Detached Ed25519 signature over manifest + files.txt
└── application.toml    Optional: vapp graphical app metadata
```

### Why tar + zstd?

- Standard tools can inspect and extract packages without `vld`
- zstd provides good compression with fast decompression (better than gzip, comparable to xz)
- No proprietary format that ties packages to a specific binary
- Easy to verify contents with standard utilities

## `manifest.toml`

The package manifest is a TOML file. All fields are required unless marked optional.

```toml
[package]
name = "firefox"
version = "128.0"
epoch = 0                         # Increment when version scheme changes
description = "Mozilla Firefox web browser"
license = "MPL-2.0"
architecture = "x86_64"           # x86_64, aarch64, any
maintainer = "Veldra Team <packages@veldra.org>"
source_url = "https://archive.mozilla.org/pub/firefox/releases/128.0/source/firefox-128.0.source.tar.xz"
checksum = "sha256:..."           # Source checksum for reproducibility

[dependencies]
runtime = ["glibc>=2.38", "gtk3>=3.24", "mesa", "pipewire"]
build = ["cargo", "clang", "python3"]   # Build-time only, not installed
optional = ["ffmpeg", "hunspell"]       # Optional runtime enhancements

[provides]
virtual = ["web-browser"]         # Virtual package names this satisfies
binaries = ["/usr/bin/firefox"]

[conflicts]
packages = []                     # Cannot coexist with these packages

[replaces]
packages = []                     # Silently replaces these packages on install

[install]
pre_install = ""                  # Shell fragment run before install (discouraged)
post_install = ""                 # Shell fragment run after install
pre_remove = ""
post_remove = ""
# NOTE: Install scripts run as root. They are sandboxed and network-blocked.
# Avoid them. If you need them, justify in the package review.
```

### Version Constraints

| Operator | Meaning |
|---|---|
| `>=1.0` | version 1.0 or later |
| `=1.0` | exactly version 1.0 |
| `>1.0` | strictly greater than 1.0 |
| `<2.0` | strictly less than 2.0 |
| `~=1.2` | compatible release: `>=1.2, <2.0` |

Virtual packages (e.g., `web-browser`, `dbus-impl`) have no version.

### Epoch

If a package's versioning scheme changes incompatibly (e.g., `20240101` to `1.0`),
increment `epoch`. The effective version for comparison is `epoch:version`.

## `files.txt`

One line per installed file. Format:

```
BLAKE3:<hex>  <type>  <path>
```

Where `<type>` is:
- `f` — regular file
- `d` — directory
- `l` — symlink (path includes `-> target`)
- `c` — config file (preserved on upgrade; user edits kept)

Example:

```
BLAKE3:9f86d0818...  f  /usr/bin/firefox
BLAKE3:000000000...  d  /usr/share/firefox
BLAKE3:aabbcc...     l  /usr/bin/firefox -> /usr/lib/firefox/firefox-bin
BLAKE3:b1b2b3...     c  /etc/firefox/syspref.js
```

Config files (`c`) are never overwritten on upgrade if the user has modified them.
`vld` shows a diff and asks what to do.

## `payload.tar.zst`

A tar archive of the files to install, with paths relative to the filesystem root.
Example entries:

```
usr/bin/firefox
usr/lib/firefox/
usr/lib/firefox/firefox
usr/share/applications/firefox.desktop
usr/share/man/man1/firefox.1.gz
```

The payload does not contain `/etc/` config files by default. They are placed in
`/usr/share/<package>/defaults/` and symlinked or copied on first install only.

## `signature.ed25519`

A detached Ed25519 signature over `SHA256(manifest.toml || files.txt)`, where `||`
denotes concatenation.

- Signed by the repository's signing key
- `vld install` verifies before extraction
- Users can import additional trusted keys for community repositories:
  ```
  vld key import community.pub --trust community
  ```
- Unsigned packages are rejected by default
- `vld install --allow-unsigned ./local.vldpkg` for development only

## `application.toml` (Optional)

Present only in packages that install graphical applications. Used by `vapp` to
select the correct backend and services.

```toml
[application]
graphical = true

# Preferred backend for vapp (auto, cage, gamescope, xorg)
preferred_backend = "cage"

# Wayland support level
wayland = true         # Has native Wayland backend
xwayland = true        # Can run under XWayland if needed

# Runtime requirements
requires_portal = true       # Needs xdg-desktop-portal
requires_audio = true        # Needs PipeWire
requires_secret_service = false

# Behavioural hints for vapp
multi_window = false         # Opens multiple windows (Cage limitation)
desktop_required = false     # Requires a full DE to function correctly

# Application type hints
categories = ["browser", "internet"]
is_game = false
is_electron = false          # Electron apps need ozone hint
```

These fields inform `vapp` but are not enforced at install time. The package
maintainer is responsible for accuracy. `vapp doctor --app firefox` will validate
them against the installed binary.

## Creating a Package

Packages are built from recipe files using `vld-build`:

```bash
vld-build ./recipes/firefox/recipe.toml
```

The output is a `.vldpkg` file ready for installation or repository upload.
See [RECIPE_FORMAT.md](RECIPE_FORMAT.md) for the recipe format.

## Inspecting a Package

```bash
# List contents without installing
vld info ./firefox-128.0-x86_64.vldpkg

# Extract payload manually (for debugging)
tar -xaf ./firefox-128.0-x86_64.vldpkg payload.tar.zst
tar -xaf payload.tar.zst

# Check signature without installing
vld verify ./firefox-128.0-x86_64.vldpkg --offline
```

## Package Naming Conventions

| Pattern | Example | Meaning |
|---|---|---|
| `name` | `firefox` | Main package |
| `name-libs` | `mesa-libs` | Shared libraries |
| `name-devel` | `wayland-devel` | Headers and static libs |
| `name-docs` | `python-docs` | Documentation |
| `name-locale-XX` | `firefox-locale-ru` | Locale data |
| `lib32-name` | `lib32-glibc` | 32-bit multilib |

## Security Notes

- `vld` never executes install scripts without explicit user consent when scripts
  are present and non-trivial. A warning is shown and confirmation required.
- Build scripts have no network access by default (`vld-build --network` to allow).
- Packages do not run as root at runtime unless explicitly required and documented.
- The SBOM (Software Bill of Materials) is generated automatically from `manifest.toml`.
