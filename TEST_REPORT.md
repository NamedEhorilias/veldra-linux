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

## Tests NOT Executed (and Why)

1. **Physical Hardware Validation (ASUS Prime B450M-K II, Ryzen 5 1600, RX 470, AIC8800D80 USB, USB BT 5.1, 1080p 180Hz):**
   - Cannot be tested from the current laptop host. Real hardware testing requires booting the ISO on the target PC.
2. **Live Graphical Session for MacShell + Hyprland + 180Hz Wayland:**
   - Not executed inside a nested Wayland/QEMU GPU session because the target RX 470 + 180Hz display and Quickshell AUR package are not present in the headless chroot.
3. **Real Game Frametime / 1% Low Benchmarks (Minecraft, Sober, GTA V, BeamNG.drive, The Sims 4):**
   - Not measured; no fabricated FPS numbers are claimed.
4. **`shellcheck`, `cargo-audit`, `lynis`:**
   - Not installed on the host machine during this audit run.
