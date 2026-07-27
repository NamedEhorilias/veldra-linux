# Veldra Linux: Project Roadmap

This roadmap is an honest, realistic plan for a solo developer utilizing AI assistance to bootstrap Veldra Linux from scratch. It prioritizes a pragmatic approach, focusing on foundational tooling and minimal bootable images before tackling graphical environments and complex desktop profiles.

## Feasibility Assessment (Honest)
Bootstrapping a Linux distribution from scratch is a massive undertaking, typically requiring a team of experienced developers. However, by leveraging AI assistance for boilerplate, build scripts, and documentation, and by building upon established upstream projects (Linux kernel, glibc, Wayland, etc.), a solo developer can realistically achieve a working prototype.

The timeline is aggressive but achievable if scoped strictly. The biggest risk is scope creep.
Success relies on avoiding "reinventing the wheel" wherever possible, relying heavily on modern tooling (Rust) for the unique components (`vld`, `vapp`), and accepting that the initial releases will be minimal and rough.

## Phase 0: Architecture & Documentation (Current — Week 1)
- **Status:** IN PROGRESS
- **Focus:** Define architecture, branding, docs. NO code yet.
- **Deliverables:**
  - Core architecture documents (System Design, Package Manager Specs).
  - Veldra branding and visual identity guidelines.
  - This Roadmap and initial project documentation structure.
- **Risks:** Over-designing before building; analysis paralysis.
- **Definition of Done:** All core specification documents are written, reviewed, and finalized in the repository. No code has been written.
- **Dependencies:** None.

## Phase 1: vapp Prototype (Weeks 2-3)
- **Focus:** Rust workspace, cage backend, session management, `--explain`, doctor. Test with nested cage or QEMU.
- **Deliverables:**
  - Initial Rust workspace setup.
  - `vapp` CLI prototype with basic session management.
  - Integration with `cage` as the Wayland compositor backend.
  - Implementation of `vapp --explain` and `vapp doctor` subcommands.
- **Risks:** Cage integration complexities; Wayland protocol nuances in a nested environment.
- **Definition of Done:** `vapp` can launch a simple application (e.g., foot terminal) within a nested `cage` session, and the `doctor` command correctly identifies missing host dependencies.
- **Dependencies:** Rust toolchain, Cage, Wayland development headers.

## Phase 2: Package Manager Foundation (Weeks 4-6)
- **Focus:** `vld` CLI in Rust, `.vldpkg` format, TOML, SQLite, basic commands. `hello-veldra` test package.
- **Deliverables:**
  - `vld` CLI prototype (`install`, `remove`, `search`).
  - Definition and parser for the `.vldpkg` archive format.
  - SQLite database integration for local package state tracking.
  - TOML-based package build recipes.
  - A verifiable `hello-veldra` dummy package.
- **Risks:** Database schema design flaws; archive format performance issues.
- **Definition of Done:** `vld` can successfully build, install, query, and remove the `hello-veldra` package using the local SQLite state.
- **Dependencies:** Phase 1 (Rust workspace), SQLite library.

## Phase 3: Bootstrap & Minimal Root (Weeks 7-10)
- **Focus:** Void glibc build env, build harness, core toolchain. Bootable QEMU image, no systemd verification.
- **Deliverables:**
  - A repeatable build harness (chroot/container based on Void Linux glibc).
  - Cross-compiled core toolchain (binutils, GCC, glibc).
  - Compilation of essential coreutils and the Linux kernel.
  - A minimal, non-graphical bootable QEMU image.
  - Verification that the system boots without systemd (using a simpler init or no init if just dropping to a shell).
- **Risks:** Cross-compilation nightmares; glibc/kernel version mismatches; bootstrap dependency cycles.
- **Definition of Done:** A script exists that produces a QEMU image capable of booting to a TTY shell, utilizing only packages built by the Veldra build harness.
- **Dependencies:** Phase 2 (for packaging the core components, optionally), upstream kernel/glibc/toolchain sources.

## Phase 4: Live ISO (Weeks 11-14)
- **Focus:** mkinitcpio, squashfs, Limine, UEFI boot, installer prototype.
- **Deliverables:**
  - Initial RAM disk generation process (`mkinitcpio` or custom dracut configuration).
  - Squashfs image creation from the minimal root.
  - Limine bootloader integration for UEFI and BIOS support.
  - A text-based installer prototype to lay the system onto a virtual disk.
  - A bootable Live ISO.
- **Risks:** UEFI bootloader configuration nuances across different firmware; squashfs performance tuning.
- **Definition of Done:** A self-contained ISO file that boots on QEMU (UEFI mode) into a live environment, providing a script to install to a virtual hard drive.
- **Dependencies:** Phase 3.

## Phase 5: Graphical Runtime (Weeks 15-18)
- **Focus:** Package Mesa/Wayland/Cage/PipeWire/portals, test `vapp` from TTY in QEMU.
- **Deliverables:**
  - Veldra packages for the graphics stack: Mesa, Wayland, Xwayland.
  - Packages for multimedia and desktop integration: PipeWire, WirePlumber, xdg-desktop-portal.
  - Package for `cage`.
  - Integration testing of `vapp` in the actual Veldra environment.
- **Risks:** Hardware acceleration issues in virtualized environments (virtio-gpu); complex dependency chains for Mesa and PipeWire.
- **Definition of Done:** Booting the Veldra QEMU image to a TTY, logging in, and successfully launching a graphical application via `vapp` (utilizing Cage and Mesa).
- **Dependencies:** Phase 3, Phase 4, Phase 1 (`vapp`), Phase 2 (`vld`).

## Phase 6: Desktop Profiles (Weeks 19-24)
- **Focus:** GNOME/KDE/Hyprland packaging and testing without systemd.
- **Deliverables:**
  - Packaging the core components of GNOME (Mutter, GNOME Shell).
  - Packaging the core components of KDE Plasma (KWin, Plasma Desktop).
  - Packaging Hyprland and necessary wlroots dependencies.
  - Ensuring these environments launch correctly without relying on `systemd` (using alternative session managers or launch scripts).
- **Risks:** Desktop environments heavily assume `systemd` presence (especially GNOME and KDE); patching or creating shims will be highly time-consuming.
- **Definition of Done:** Three separate Veldra QEMU images (or selectable profiles), each successfully booting into a functional GNOME, KDE, or Hyprland session.
- **Dependencies:** Phase 5.

## Phase 7: Repository & Distribution (Weeks 25-30)
- **Focus:** Signing, mirrors, CI, binary hosting.
- **Deliverables:**
  - Package signing infrastructure (GPG or signify).
  - Implementation of repository synchronization and mirror management in `vld`.
  - Automated CI pipelines (GitHub Actions/GitLab CI) to build packages from source on commit.
  - A publicly accessible binary repository hosting the core packages.
- **Risks:** Infrastructure costs; securing the signing keys; CI build times for large packages (like the kernel or web browsers).
- **Definition of Done:** A user can download the Live ISO, install Veldra, and run `vld install <package>` to securely download and install a binary package from the official mirror.
- **Dependencies:** Phase 2, Phase 6.

## Phase 8: Polish & Community (Weeks 31+)
- **Focus:** Docs, porting apps, Flatpak, ARM64, security.
- **Deliverables:**
  - Comprehensive user and developer documentation (wiki).
  - Expanding the package repository (porting popular applications).
  - Full Flatpak support and integration for robust sandboxed app delivery.
  - Initial porting efforts to the ARM64 architecture (e.g., Raspberry Pi).
  - Security audits, hardening, and establishing an updates policy.
- **Risks:** Burnout; maintaining momentum post-release; keeping up with upstream security patches.
- **Definition of Done:** Ongoing process. Marked by regular stable releases and active community engagement.
- **Dependencies:** Phase 7.

## What Requires Community
While a solo developer can bootstrap the foundation, a thriving OS needs a community for:
- **Package Maintenance:** Keeping thousands of packages up-to-date is impossible for one person.
- **Hardware Testing:** Verifying Veldra on diverse hardware configurations (Nvidia, AMD, specific laptops, niche peripherals).
- **Translations & Documentation:** Localizing the OS and writing comprehensive user guides.
- **Desktop Environment Shims:** Maintaining the non-systemd patches and shims required for complex DEs over time.
- **Security Audits:** Independent review of the unique components (`vld`, `vapp`).

## What Veldra is NOT
- **Not a systemd clone/wrapper:** Veldra explicitly avoids systemd and explores alternative init and session management paradigms.
- **Not a beginner-friendly "just works" distro (initially):** Early versions will require terminal knowledge and an understanding of Linux internals.
- **Not a monolithic, kitchen-sink OS:** It focuses on a minimal base, modularity, and explicit user intent via `vapp` and `vld`.
- **Not a drop-in replacement for Ubuntu/Fedora:** It has different paradigms, packaging, and tooling that require adaptation.
