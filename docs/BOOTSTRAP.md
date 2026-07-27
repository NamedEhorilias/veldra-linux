# Veldra Linux Bootstrap Strategy

> **Status**: All sections in this document are [PLANNED]. Bootstrap work begins in Phase 3 (weeks 7–10 per roadmap). This document defines the intended process; no build infrastructure exists yet.

---

## Table of Contents

1. [Overview](#1-overview)
2. [Why Void Linux as the Seed](#2-why-void-linux-as-the-seed)
3. [The 3-Stage Rebuild Process](#3-the-3-stage-rebuild-process)
4. [Build Environment Requirements](#4-build-environment-requirements)
5. [Stage 0 — Host Seed Setup](#5-stage-0--host-seed-setup)
6. [Stage 1 — Cross-Compiled Toolchain](#6-stage-1--cross-compiled-toolchain)
7. [Stage 2 — Build Utilities and Early vld-build](#7-stage-2--build-utilities-and-early-vld-build)
8. [Stage 3 — Native Rebuild](#8-stage-3--native-rebuild)
9. [Verification](#9-verification)
10. [Future: ARM64 Bootstrap](#10-future-arm64-bootstrap)
11. [Known Risks and Limitations](#11-known-risks-and-limitations)
12. [Status Table](#12-status-table)

---

## 1. Overview

Building Veldra Linux from scratch requires a bootstrap phase: a controlled process of using an existing trusted Linux environment as a seed to compile the entire Veldra base system from source. The result is a fully self-hosting system where every binary was compiled by Veldra's own toolchain from Veldra's own recipes — with no external distribution's artifacts remaining.

### Goal

The bootstrap process has one clear end state: a Veldra system that can build itself. Specifically:

- All binaries in the final system are compiled by Veldra's own `gcc` toolchain.
- All libraries are built from Veldra source recipes.
- No files, scripts, or metadata from the seed distribution (Void Linux) survive into the final image.
- The system is self-hosting: `vld-build` can rebuild any package from source on the live system.

### What Bootstrap Is Not

Bootstrap is not the installer. It produces the base system tarball and package repository that the installer deploys. End users never run the bootstrap process.

---

## 2. Why Void Linux as the Seed [PLANNED]

The bootstrap process requires an existing Linux userspace to host the initial compilation. Any functional Linux system could serve this role, but Void Linux was chosen for specific practical reasons.

### Reasons for Choosing Void Linux

| Criterion | Why It Matters | Void Linux |
| :--- | :--- | :--- |
| **No systemd** | The build environment should not have systemd in the process tree, as it would complicate chroot isolation and is philosophically misaligned with Veldra. | Void uses runit — no systemd dependency. |
| **glibc variant** | Veldra targets glibc (required for Steam, Wine, Proton, NVIDIA). The host should use the same C library to reduce ABI friction in Stage 1. | Void offers an official glibc variant. |
| **xbps availability** | Void's package manager (`xbps`) supports installing a rootfs tarball cleanly, making Stage 0 setup scriptable and reproducible. | Native `xbps-install` + rootfs tarballs available. |
| **Minimal base** | A lean seed reduces the surface area of foreign artifacts that could silently propagate into the build. | Void base is small and well-defined. |
| **Active maintenance** | An unmaintained seed is a security and reliability risk. | Void Linux is actively maintained. |

### Honesty About the Seed

Void Linux is a **temporary scaffold**. It exists only to compile Stage 1. By the end of Stage 3, zero Void Linux files, paths, or metadata will exist in the Veldra system. The seed is discarded. Its runit init system, xbps package database, and all Void-compiled binaries are replaced entirely.

Choosing Void does not make Veldra a Void derivative. It is equivalent to using a hammer to build a house — the hammer is not part of the structure.

---

## 3. The 3-Stage Rebuild Process [PLANNED]

The bootstrap follows a three-stage pattern common to independent Linux distributions (similar to Linux From Scratch). Each stage increases self-reliance until the system can build itself without any external tools.

```
┌─────────────────────────────────────────────────────────────────┐
│  Stage 0: Void Linux glibc chroot (seed host)                   │
│  → provides: bash, make, gcc, binutils, curl, xbps              │
└──────────────┬──────────────────────────────────────────────────┘
               │ compiles
               ▼
┌─────────────────────────────────────────────────────────────────┐
│  Stage 1: Cross-compiled Veldra toolchain                       │
│  → produces: binutils, gcc, glibc, linux-headers                │
│  → target: x86_64-veldra-linux-gnu                              │
└──────────────┬──────────────────────────────────────────────────┘
               │ compiles
               ▼
┌─────────────────────────────────────────────────────────────────┐
│  Stage 2: Temporary native build environment                    │
│  → produces: bash, coreutils, make, python, vld-build (early)   │
│  → all compiled by Stage 1 toolchain, runs natively in chroot   │
└──────────────┬──────────────────────────────────────────────────┘
               │ compiles
               ▼
┌─────────────────────────────────────────────────────────────────┐
│  Stage 3: Full native rebuild                                   │
│  → compiles entire base system from Veldra recipes              │
│  → vld-build manages all packages                               │
│  → verification pass: no Void artifacts remain                  │
│  → output: self-hosting Veldra base tarball + package repo      │
└─────────────────────────────────────────────────────────────────┘
```

Each stage produces outputs consumed by the next. No stage is skippable.

---

## 4. Build Environment Requirements [PLANNED]

The host machine running the bootstrap must satisfy these requirements before Stage 0 begins.

### Hardware

| Resource | Minimum | Recommended |
| :--- | :--- | :--- |
| CPU | x86_64, 4 cores | 8+ cores (GCC parallelism) |
| RAM | 8 GB | 16 GB |
| Disk | 40 GB free | 80 GB (build artefacts + src) |
| Network | Required for source downloads | — |

### Host System Packages

The host (which will run the Void chroot) needs these base utilities:

```
bash >= 5.0
curl or wget
xz, zstd, gzip, bzip2 (archive tools)
tar
git
make
sudo or root access (for chroot, mount)
```

### Reproducibility Requirements

- All source tarballs must be verified against published checksums (SHA-256 or BLAKE3) before use.
- Build dates and host usernames must not be embedded in output binaries. Configure `gcc` and related tools with reproducibility flags where supported.
- The build scripts must be version-controlled in the Veldra repository.

---

## 5. Stage 0 — Host Seed Setup [PLANNED]

Stage 0 establishes the Void Linux glibc chroot that will host all Stage 1 compilations.

### 5.1 Download and Verify the Void Rootfs

```bash
# Download Void Linux glibc rootfs tarball
VOID_VERSION="20240314"
VOID_ARCH="x86_64"
VOID_TARBALL="void-${VOID_ARCH}-ROOTFS-${VOID_VERSION}.tar.xz"
VOID_URL="https://repo-default.voidlinux.org/live/${VOID_VERSION}/${VOID_TARBALL}"

curl -LO "${VOID_URL}"
curl -LO "${VOID_URL}.sha256"

# Verify checksum
sha256sum -c "${VOID_TARBALL}.sha256"
```

### 5.2 Extract and Configure the Chroot

```bash
VELDRA_SYSROOT="/opt/veldra-bootstrap"
mkdir -p "${VELDRA_SYSROOT}"

tar -xJf "${VOID_TARBALL}" -C "${VELDRA_SYSROOT}"

# Bind-mount host kernel interfaces
mount --bind /proc   "${VELDRA_SYSROOT}/proc"
mount --bind /sys    "${VELDRA_SYSROOT}/sys"
mount --bind /dev    "${VELDRA_SYSROOT}/dev"
mount --bind /dev/pts "${VELDRA_SYSROOT}/dev/pts"
```

### 5.3 Update the Void Seed

```bash
chroot "${VELDRA_SYSROOT}" /bin/bash -c "
  xbps-install -Syu
  xbps-install -y base-devel curl git python3 texinfo
"
```

> Note: This is the only time `xbps` is used. It exists only to prepare the build host. It is never used to install anything into the final Veldra system.

### 5.4 Create the Build User

```bash
chroot "${VELDRA_SYSROOT}" /bin/bash -c "
  useradd -m -s /bin/bash veldra-build
  echo 'veldra-build ALL=(ALL) NOPASSWD: ALL' >> /etc/sudoers
"
```

---

## 6. Stage 1 — Cross-Compiled Toolchain [PLANNED]

Stage 1 builds a cross-toolchain inside the Void chroot. The toolchain targets `x86_64-veldra-linux-gnu` and is capable of producing binaries that run on bare metal outside the chroot.

### Component Build Order

The order is strict due to circular dependencies between gcc and glibc:

```
1. linux-headers   (kernel API headers — no compilation needed)
2. binutils        (cross assembler, linker: x86_64-veldra-linux-gnu-{as,ld,...})
3. gcc (stage 1)   (C compiler only, no libgcc or libstdc++ yet)
4. glibc           (C library, built with stage-1 gcc)
5. gcc (stage 2)   (full C/C++ compiler with libgcc, libstdc++, built against Veldra glibc)
```

### Target Triple

All Stage 1 tools use the target triple `x86_64-veldra-linux-gnu`. This distinguishes Veldra-compiled tools from the Void host tools throughout the build process.

### 6.1 Linux Kernel Headers

```bash
LINUX_VERSION="6.9"
curl -LO "https://cdn.kernel.org/pub/linux/kernel/v6.x/linux-${LINUX_VERSION}.tar.xz"
# verify checksum
tar -xJf "linux-${LINUX_VERSION}.tar.xz"
cd "linux-${LINUX_VERSION}"
make ARCH=x86_64 INSTALL_HDR_PATH=/tools headers_install
```

### 6.2 Binutils (Cross)

```bash
BINUTILS_VERSION="2.42"
# configure flags
../binutils-${BINUTILS_VERSION}/configure \
  --prefix=/tools \
  --target=x86_64-veldra-linux-gnu \
  --with-sysroot="${VELDRA_SYSROOT}" \
  --disable-nls \
  --disable-werror
make -j$(nproc)
make install
```

### 6.3 GCC Stage 1 (C only)

```bash
GCC_VERSION="14.1.0"
../gcc-${GCC_VERSION}/configure \
  --prefix=/tools \
  --target=x86_64-veldra-linux-gnu \
  --with-sysroot="${VELDRA_SYSROOT}" \
  --with-newlib \
  --without-headers \
  --enable-languages=c \
  --disable-shared \
  --disable-threads \
  --disable-libatomic \
  --disable-libgomp \
  --disable-libquadmath \
  --disable-libssp \
  --disable-libstdcxx \
  --disable-nls
make -j$(nproc) all-gcc all-target-libgcc
make install-gcc install-target-libgcc
```

### 6.4 glibc (Veldra C Library)

Built with `--enable-multi-arch` and 32-bit multilib support, as required by Steam, Wine, Proton, and NVIDIA.

```bash
GLIBC_VERSION="2.39"
../glibc-${GLIBC_VERSION}/configure \
  --prefix=/usr \
  --host=x86_64-veldra-linux-gnu \
  --build=$(../glibc-${GLIBC_VERSION}/scripts/config.guess) \
  --enable-kernel=6.1 \
  --with-headers=/tools/include \
  --enable-multi-arch
make -j$(nproc)
make DESTDIR="${VELDRA_SYSROOT}" install
```

32-bit (i686) glibc is compiled separately with `--host=i686-veldra-linux-gnu` and installed to `/lib32` and `/usr/lib32`.

### 6.5 GCC Stage 2 (Full C/C++)

```bash
../gcc-${GCC_VERSION}/configure \
  --prefix=/tools \
  --target=x86_64-veldra-linux-gnu \
  --with-sysroot="${VELDRA_SYSROOT}" \
  --enable-languages=c,c++ \
  --enable-shared \
  --enable-threads=posix \
  --enable-__cxa_atexit \
  --enable-clocale=gnu \
  --enable-multilib \
  --with-multilib-list=m64,m32 \
  --disable-nls
make -j$(nproc)
make install
```

---

## 7. Stage 2 — Build Utilities and Early vld-build [PLANNED]

Stage 2 uses the Stage 1 toolchain to build a minimal but complete native build environment inside a new chroot at a separate path (`/opt/veldra-stage2`). This environment is entirely Veldra-compiled and contains none of the original Void binaries.

### 7.1 Packages Built in Stage 2

| Package | Purpose |
| :--- | :--- |
| `bash` | Shell for build scripts |
| `coreutils` | Basic file and text utilities |
| `diffutils`, `findutils`, `gawk` | Build-time tooling |
| `grep`, `gzip`, `make` | Standard build dependencies |
| `patch`, `sed`, `tar` | Source patching and archiving |
| `xz`, `zstd` | Compression for packages |
| `perl`, `python3` | Required by many configure scripts |
| `texinfo`, `m4`, `autoconf`, `automake` | Autotools chain |
| `pkg-config` | Build-time dependency resolution |
| `curl`, `ca-certificates` | Source downloads during Stage 3 |
| `vld-build` (early) | Veldra's own build system — see below |

### 7.2 Early vld-build

`vld-build` is Veldra's package build tool (written in Rust). In Stage 2, a minimal version is compiled that can:

- Read Veldra recipe files (`.vld-recipe` TOML format).
- Fetch and verify source tarballs.
- Run `configure`, `make`, `make install` with Veldra-standard flags.
- Produce `.vldpkg` archives (see ARCHITECTURE.md §6.2).

The full `vld-build` feature set (source patching, dependency tracking, signing) is completed in Stage 3 once it can compile itself.

### 7.3 Chroot Isolation for Stage 2

Stage 2 runs in an isolated chroot with no access to the Void filesystem:

```bash
STAGE2_ROOT="/opt/veldra-stage2"
# only bind-mount kernel interfaces — no Void paths
mount --bind /proc    "${STAGE2_ROOT}/proc"
mount --bind /sys     "${STAGE2_ROOT}/sys"
mount -t devtmpfs devtmpfs "${STAGE2_ROOT}/dev"
```

---

## 8. Stage 3 — Native Rebuild [PLANNED]

Stage 3 is the definitive build. Every package in the Veldra base system is compiled natively from a Veldra recipe, using the Stage 2 toolchain. The output is the final Veldra base tarball and initial package repository.

### 8.1 Build Order for the Base System

The build order is governed by `vld-build`'s dependency solver. The approximate sequence for the base:

```
1.  linux-headers
2.  glibc (final, with 32-bit multilib)
3.  binutils
4.  gcc (full: C, C++, Fortran)
5.  openssl, ca-certificates
6.  zlib, zstd, xz, bzip2, lz4
7.  file, readline, ncurses
8.  bash (final)
9.  coreutils, util-linux, shadow
10. e2fsprogs, btrfs-progs
11. procps-ng, psmisc, sysvinit-tools
12. openrc (init system)
13. mkinitcpio
14. limine (bootloader)
15. vld (full package manager)
16. linux kernel
17. [all remaining base packages via vld-build recipes]
```

### 8.2 Removing Void Artifacts

Between Stage 2 and Stage 3, the Stage 2 environment is used exclusively as the build host. After Stage 3 completes, the final Veldra root filesystem is assembled at a clean path (`/opt/veldra-final`) with no reference to either the Void seed or the Stage 2 intermediate environment.

The verification step (Section 9) confirms the clean state before the tarball is packaged.

### 8.3 32-bit Multilib

glibc's 32-bit libraries and the corresponding 32-bit gcc multilib are built and installed to standard locations:

```
/lib/ld-linux.so.2          (32-bit dynamic linker)
/lib32/                     (32-bit shared libraries)
/usr/lib32/                 (additional 32-bit libraries)
```

This is required for Steam (still ships 32-bit binaries), Wine, Proton, and NVIDIA's 32-bit OpenGL/Vulkan ICD.

### 8.4 OpenRC Integration

OpenRC is compiled and installed as the init system during Stage 3. Configuration:

- `rc.conf` sets default runlevel and log backend.
- Service scripts for: `dbus`, `elogind`, `seatd`, `udev`, `sshd`, `NetworkManager`.
- `supervise-daemon` enabled for services requiring process supervision.
- No systemd compatibility layer. No `systemd-shim`.

---

## 9. Verification [PLANNED]

After Stage 3 completes and before packaging the output tarball, a verification pass must confirm that the final Veldra root contains no Void Linux artifacts.

### 9.1 ELF Interpreter Check

Every ELF binary in the final root must use Veldra's dynamic linker:

```bash
find /opt/veldra-final -type f -executable | while read bin; do
  interp=$(readelf -l "$bin" 2>/dev/null | grep "interpreter" | grep -oP '(?<=: ).*(?=\])')
  if [[ -n "$interp" && "$interp" != *"veldra"* && "$interp" != "/lib64/ld-linux-x86-64.so.2" ]]; then
    echo "FOREIGN INTERPRETER: $bin -> $interp"
  fi
done
```

> The final system uses the standard path `/lib64/ld-linux-x86-64.so.2`. The "no Void artifacts" check means verifying no binary was linked against a path that only exists in the Void environment, and that `readelf -d` shows no `RPATH` or `RUNPATH` pointing outside the Veldra sysroot.

### 9.2 Package Database Audit

The `vld` package database should account for every installed file:

```bash
# List all files not owned by any vld package
vld verify --unowned-files /opt/veldra-final
# Expected output: empty (all files owned)
```

### 9.3 xbps Absence Check

```bash
# Void's package manager must not exist
[ -e /opt/veldra-final/usr/bin/xbps-install ] && echo "FAIL: xbps present" || echo "PASS: no xbps"
[ -e /opt/veldra-final/var/db/xbps ] && echo "FAIL: xbps database present" || echo "PASS: no xbps db"
```

### 9.4 runit Absence Check

```bash
# Void uses runit; Veldra uses OpenRC
[ -e /opt/veldra-final/sbin/runit ] && echo "FAIL: runit present" || echo "PASS: no runit"
[ -d /opt/veldra-final/etc/sv ] && echo "FAIL: runit service dir present" || echo "PASS: no /etc/sv"
```

### 9.5 Systemd Absence Check

```bash
[ -e /opt/veldra-final/lib/systemd ] && echo "FAIL: systemd lib dir present" || echo "PASS: no systemd"
[ -e /opt/veldra-final/usr/bin/systemctl ] && echo "FAIL: systemctl present" || echo "PASS: no systemctl"
```

### 9.6 Build Reproducibility Verification (Future)

Once the toolchain is stable, builds should be reproducible byte-for-byte across two independent runs. This is a deferred goal; infrastructure for it (e.g., using `diffoscope`) will be added in a later phase.

---

## 10. Future: ARM64 Bootstrap [PLANNED]

Veldra does not currently target ARM64 (aarch64). A future ARM64 bootstrap would follow the same 3-stage strategy with these differences:

| Aspect | x86_64 (current) | aarch64 (future) |
| :--- | :--- | :--- |
| Seed | Void Linux glibc x86_64 | Void Linux glibc aarch64 (or cross-compile from x86_64 host) |
| Target triple | `x86_64-veldra-linux-gnu` | `aarch64-veldra-linux-gnu` |
| 32-bit multilib | Required (Steam, Wine) | Not required (no ARM Steam/Wine) |
| Bootloader | Limine | Limine (has aarch64 EFI support) |
| Kernel config | Standard x86_64 defconfig | `defconfig` for aarch64 |

A cross-compile path (building the aarch64 toolchain on an x86_64 host) is preferable for CI/CD, as building natively on constrained ARM hardware is slow. This would add a Stage 0.5: building a cross-compiler from x86_64 targeting aarch64.

ARM64 support is not on the current roadmap and will not be planned until after the x86_64 bootstrap is complete and stable.

---

## 11. Known Risks and Limitations [PLANNED]

These are honest assessments of risks in the planned bootstrap approach.

### Risk: GCC/glibc Circular Dependency Complexity

Building a cross-toolchain from scratch requires navigating the circular dependency between gcc and glibc (gcc needs glibc headers; glibc needs gcc). The 2-phase gcc build (stage 1: C-only, no libgcc; stage 2: full with libgcc and libstdc++) is the standard solution, but it is fragile. Version mismatches between gcc, glibc, and binutils are a common failure point.

**Mitigation**: Pin all toolchain component versions together. Maintain a tested version matrix. Document any patches required.

### Risk: Build Time

A full 3-stage bootstrap on a typical developer machine will take multiple hours. Stage 1 alone (two gcc builds) can take 2–4 hours on 8 cores.

**Mitigation**: Provide a cached Stage 1 toolchain tarball for developers who only need to work on Stage 2/3 packages.

### Risk: Reproducibility

Without careful configuration, different build machines will produce different binaries (embedded timestamps, host paths, etc.). This makes it hard to verify that the bootstrap output is trustworthy.

**Mitigation**: Use reproducibility flags throughout (`-ffile-prefix-map`, `SOURCE_DATE_EPOCH`, etc.). Adopt `diffoscope` for comparison once the process is stable.

### Risk: 32-bit Multilib Complexity

Supporting i686 multilib alongside x86_64 significantly complicates the glibc and gcc builds. Some packages do not support multilib builds well.

**Mitigation**: Isolate 32-bit library builds. Test Steam, Wine, and Proton against the multilib libraries at each Stage 3 rebuild.

### Risk: Upstream Source Availability

The bootstrap process fetches sources from upstream mirrors. If an upstream tarball is removed or changed, the build breaks.

**Mitigation**: Mirror all source tarballs in a Veldra-controlled source repository. Verify all tarballs against published checksums before use.

### Limitation: No Incremental Bootstrap

The current design performs a full bootstrap from scratch. There is no mechanism to resume a failed build midway through a stage. A failure in late Stage 3 requires restarting Stage 3.

**Future work**: Implement checkpoint/resume in `vld-build` for long stage 3 runs.

---

## 12. Status Table

| Component | Status | Notes |
| :--- | :--- | :--- |
| Bootstrap design and documentation | DONE | This document |
| Void Linux seed selection and rationale | DONE | Decision documented |
| Stage 0 scripts (Void chroot setup) | PLANNED | Not started — Phase 3 (week 7+) |
| Stage 1: binutils cross | PLANNED | Not started |
| Stage 1: gcc stage 1 (C only) | PLANNED | Not started |
| Stage 1: glibc + 32-bit multilib | PLANNED | Not started |
| Stage 1: gcc stage 2 (full) | PLANNED | Not started |
| Stage 2: base utilities | PLANNED | Not started |
| Stage 2: early vld-build | PLANNED | Depends on vld-build Rust implementation |
| Stage 3: full base system recipes | PLANNED | Requires vld-build and all package recipes |
| Stage 3: OpenRC integration | PLANNED | Depends on Stage 3 completion |
| Stage 3: Limine bootloader | PLANNED | Depends on Stage 3 completion |
| Verification scripts | PLANNED | Not started |
| CI/CD bootstrap pipeline | PLANNED | Not started |
| ARM64 bootstrap | PLANNED | Out of scope until x86_64 bootstrap is stable |
| Reproducible builds | PLANNED | Deferred — post-stable-bootstrap |

---

*Last updated: 2026-07-27. Maintained by the Veldra Linux project.*
