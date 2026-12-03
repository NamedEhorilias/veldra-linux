# Veldra Linux Verification & Chaos Test Report (TEST_REPORT.md)

Date: 2026-12-02
Test Suite: `tests/operation_break_veldra.sh` + `cargo test --workspace` + chroot DKMS verification.

## Executed & Verified Tests

| Test Category | What Was Tested | Result | Evidence |
|---|---|---|---|
| Rust Static Analysis | `cargo clippy -p veldra-daemon --all-targets -- -D warnings` | PASS | 0 warnings |
| Rust Unit & Integration | `cargo test --workspace` (`vapp` 42, `vld` 31, `veldra-daemon` 8) | PASS | 81/81 passed |
| Shell Syntax & Security | `bash -n` / `sh -n` on 17 scripts, zero `--overwrite="*"`, zero `/tmp/.*$$` | PASS | 17/17 clean |
| Btrfs Atomic Rollback | Loopback 512MB Btrfs (`@`, `@home`, `@snapshots`), snapshot -> corrupt `@` -> modify `@home` -> `veldra-snap restore` | PASS | `@` restored, `@home` 100% preserved, `pre-rollback` created |
| Chaos: Mid-Rollback Power Loss | Simulated power loss leaving `@` missing on `subvolid=5` -> `veldra-rescue fix-btrfs` | PASS | `@` recovered from latest snapshot, `@home` intact |
| Error Handling | `veldra-snap restore "../evil"`, `veldra-macshell import /tmp/nonexistent` | PASS | Rejected safely with non-zero exit |
| MacShell Migration | Isolated `VELDRA_MACSHELL_HOME` import from fake Fedora `.config/` | PASS | Imported `hypr/` + `macbar/`, verified timestamped backup |
| Native DKMS AIC8800 | Built `aic8800/1.0.0` in `bootstrap/rootfs` chroot for `6.18.66-1-lts` and `7.3.6-arch1-2` | PASS | All 3 modules (`aic_load_fw`, `aic8800_fdrv`, `aic_zlp_quirk`) verified for exact `vermagic`, `depends`, `modules.dep`, `modules.alias` (`a69c:8d80` & `a69c:8d81`) |
| Daemon Footprint | Live `veldra-daemon --dry-run --interval 3000` for 4s | PASS | `VmRSS = 2440 KiB` (~2.38 MB), `CPU = 0.7%` |

## 1.1.2 Real Interactive VM Verification (2026-12-02)

- **Root cause of 94% EXT4 error -5:** Virtual disk `/tmp/veldra-vm-test.qcow2` was placed on Fedora `tmpfs` `/tmp` (7.7G total, 6.2G used -> `ENOSPC` -> VirtIO `EIO -5` -> aborted ext4 journal). Moving VM disk to real NVMe (`/var/tmp/veldra-112-vm.qcow2`, 30G) resolved it completely; installation copied 100% cleanly.
- **Real UEFI Btrfs Install & Boot Without ISO:** Installed onto 30G virtual disk (`vda1` bios_grub, `vda2` FAT32 EFI, `vda3` Btrfs `VeldraRoot` with `@`, `@home`, `@snapshots`, `@var_log`, `zram0` active). Detached ISO and booted installed Veldra Linux 1.1.2 into GRUB (`linux 7.3.6-arch1-2` + `linux-lts 6.18.66-1-lts`), SDDM, and live graphical Hyprland (`hyprland.lua`).
- **MacShell Fix Verified on Installed VM Disk:** Installed `qt6-multimedia 6.12.1-1`, `qt6-multimedia-ffmpeg 6.12.1-1`, `sox`, `ffmpeg`, `python`, `90-veldra-quickshell-qt.hook`, and verified `quickshell 0.3.2-1` (`qs --version` exits 0).
- **Still Pending Live Check:** Full clean-VM E2E run of the updated 1.1.2 installer (after final ISO rebuild is approved) and live MacShell UI interaction inside QEMU + physical hardware testing on ASUS Prime B450M-K II / RX 470 / AIC8800D80.

## 1.2.0 Final ISO End-to-End Verification (2026-12-03)

- **Image:** `iso/veldra-1.2.0-live-amd64.iso` (2.1G)
- **SHA256:** `0863ec87ab9795d6e8f52257d35682e19b8883ec75ff0155b5cb8acea7cd3c9a`
- **VM Configuration:** Brand-new empty 30G VirtIO disk, 8 GB RAM, 6 cores / 12 threads, UEFI OVMF, user-mode networking.
- **Stage 1 (Live ISO Boot):** Booted cleanly into Live Veldra 1.2.0 as `veldra` (`/home/veldra` accessible with zero `Permission denied` or `append_path` errors), `zram0 = 7.7G`, `mkfs.btrfs` present.
- **Stage 2 (Clean Install):** Ran `veldra-install` selecting Btrfs, `Europe/Kyiv`, and `5) Hyprland + MacShell`. Exited `0` in ~5 minutes, installed UEFI NVRAM (`Veldra`) + `EFI/BOOT/BOOTX64.EFI` fallback, generated both `initramfs-linux.img` (`7.3.6-arch1-2`) and `initramfs-linux-lts.img` (`6.18.66-1-lts`), verified MacShell out-of-the-box setup.
- **Stage 3 (3 Consecutive Reboots WITHOUT ISO):**
  - **Reboot #1 (`7.3.6-arch1-2`):** `zram0 = 7.7G`, `/home/veldra/.config/quickshell/MacShell/shell.qml` (26421 B), `/home/veldra/.config/quickshell/MacLock/shell.qml` (13946 B), `/home/veldra/.config/hypr/macshell.lua` (3525 B) all present out of the box; `Quickshell 0.3.2`, `awww 0.12.1`, `Hyprland 0.57.2`, `PipeWire 1.6.12`, `WirePlumber 0.5.19`, `pactl 17.0`; `vld drivers check` passed for BOTH `6.18.66-1-lts` and `7.3.6-arch1-2` (`aic_load_fw`, `aic8800_fdrv`, `aic_zlp_quirk`); `vld daemon status` (`v1.2.0`) Active (`RAM free: 91.5%`, `safe build jobs: 6`); network `NET_OK`; `systemctl --failed`: `0 loaded units`.
  - **Reboot #2 (`7.3.6-arch1-2`):** `sudo veldra-update --no-repo-sync` exited `0`, automatically created Btrfs snapshot `2026-12-03_09-50-58_pre-update`, verified kernels + DKMS modules, updated GRUB snapshot menu.
  - **Reboot #3 (Fallback LTS Kernel `6.18.66-1-lts`):** Booted cleanly into `6.18.66-1-lts`, `vld doctor` passed all 8 core checks + all 8 MacShell/Hyprland checks (`Quickshell 0.3.2`, `Qt6 Multimedia`, `qsb`, `MacLock PAM`, `No active conflicts`), `/etc/veldra-installed` present, `systemctl --failed`: `0 loaded units`.

## Tests NOT Executed (and Why)

1. **Physical Hardware Validation (ASUS Prime B450M-K II, Ryzen 5 1600, RX 470, AIC8800D80 USB, USB BT 5.1, 1080p 180Hz):**
   - Cannot be tested from the current laptop host. Real hardware testing requires booting the ISO on the target PC.
2. **Live Graphical Session for MacShell + Hyprland + 180Hz Wayland:**
   - Not executed inside a nested Wayland/QEMU GPU session because the target RX 470 + 180Hz display and Quickshell AUR package are not present in the headless chroot.
3. **Real Game Frametime / 1% Low Benchmarks (Minecraft, Sober, GTA V, BeamNG.drive, The Sims 4):**
   - Not measured; no fabricated FPS numbers are claimed.
4. **`shellcheck`, `cargo-audit`, `lynis`:**
   - Not installed on the host machine during this audit run.
