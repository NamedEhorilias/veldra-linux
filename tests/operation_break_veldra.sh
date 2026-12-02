#!/bin/bash
# Operation Break Veldra - Automated Security, Chaos & Regression Test Suite
# Runs strictly in isolated /tmp loopback images and temporary HOME directories.
# NEVER touches host Fedora disks, user files, or running host services.
set -euo pipefail

PROJECT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
cd "$PROJECT_DIR"

PASS=0
FAIL=0

pass() { echo "[PASS] $*"; PASS=$((PASS + 1)); }
fail() { echo "[FAIL] $*"; FAIL=$((FAIL + 1)); }

echo "================================================================"
echo "       OPERATION BREAK VELDRA - AUTOMATED REGRESSION SUITE      "
echo "================================================================"

# 1. Clippy strict check on veldra-daemon (0 warnings allowed)
echo -e "\n--- [1/6] Rust Clippy & Workspace Unit/Integration Tests ---"
CARGO_RUN="cargo"
if [ "$EUID" -eq 0 ] && [ -n "${SUDO_USER:-}" ]; then
    CARGO_RUN="sudo -u $SUDO_USER env PATH=/home/$SUDO_USER/.cargo/bin:$PATH cargo"
fi
if $CARGO_RUN clippy -p veldra-daemon --all-targets -- -D warnings >/dev/null 2>&1; then
    pass "cargo clippy -p veldra-daemon: 0 warnings"
else
    fail "cargo clippy -p veldra-daemon reported warnings/errors"
fi

if $CARGO_RUN test --workspace >/dev/null 2>&1; then
    pass "cargo test --workspace (vapp + vld + veldra-daemon): all passed"
else
    fail "cargo test --workspace failed"
fi

# 2. Shell syntax + security anti-pattern audit
echo -e "\n--- [2/6] Shell Script Syntax & Security Pattern Audit ---"
ALL_SH_OK=1
for f in bin/vld bin/veldra-install bin/veldra-update bin/veldra-hub bin/veldra-snap bin/veldra-power bin/veldra-shield bin/veldra-mirrors bin/veldra-run bin/veldra-proton bin/veldra-firstboot bin/veldra-wifi-aic8800 bin/veldra-rescue bin/veldra-macshell bin/veldra-drivers iso/build-iso.sh etc/profile.d/99-veldra-dev.sh; do
    if ! bash -n "$f" 2>/dev/null; then
        fail "bash -n failed for $f"
        ALL_SH_OK=0
    fi
done
sh -n etc/grub.d/41_veldra_snapshots 2>/dev/null || ALL_SH_OK=0
[ "$ALL_SH_OK" -eq 1 ] && pass "All 17 shell scripts pass syntax validation"

if grep -rn 'overwrite="\*"' bin/vld bin/veldra-update bin/veldra-install >/dev/null 2>&1; then
    fail "Unsafe --overwrite='*' still present in privileged scripts"
else
    pass "Zero unsafe --overwrite='*' flags in vld, veldra-update, veldra-install"
fi

if grep -rn '/tmp/\.veldra_bench_\$\$' bin/ >/dev/null 2>&1; then
    fail "Predictable /tmp symlink vulnerability still present"
else
    pass "Zero predictable /tmp filenames in bin/"
fi

# 3. MacShell isolated Fedora import + backup + error-handling test
echo -e "\n--- [3/6] MacShell Integration, Fedora Import & Backup Chaos Test ---"
FAKE_FEDORA=$(mktemp -d /tmp/veldra-test-fedora.XXXXXX)
FAKE_HOME=$(mktemp -d /tmp/veldra-test-home.XXXXXX)
trap 'rm -rf "$FAKE_FEDORA" "$FAKE_HOME"' EXIT

mkdir -p "$FAKE_FEDORA/.config/hypr" "$FAKE_FEDORA/.config/macbar" "$FAKE_HOME/.config/hypr"
echo "# Fedora Hyprland 180Hz config" > "$FAKE_FEDORA/.config/hypr/hyprland.conf"
echo '{"theme":"liquid"}' > "$FAKE_FEDORA/.config/macbar/settings.json"
echo "# Old Veldra config" > "$FAKE_HOME/.config/hypr/hyprland.conf"

# Test error case: nonexistent source directory must fail cleanly
if VELDRA_MACSHELL_HOME="$FAKE_HOME" ./bin/veldra-macshell import "/tmp/nonexistent-dir-$$" >/dev/null 2>&1; then
    fail "veldra-macshell import accepted nonexistent source path"
else
    pass "veldra-macshell import rejects nonexistent source cleanly"
fi

# Test real import with automatic pre-import backup
if VELDRA_MACSHELL_HOME="$FAKE_HOME" ./bin/veldra-macshell import "$FAKE_FEDORA" >/dev/null 2>&1; then
    if grep -q "Fedora Hyprland 180Hz" "$FAKE_HOME/.config/hypr/hyprland.conf" && \
       [ -f "$FAKE_HOME/.config/macbar/settings.json" ] && \
       ls "$FAKE_HOME/.local/share/veldra-macshell-backups"/*_pre-fedora-import/hypr/hyprland.conf >/dev/null 2>&1; then
        pass "MacShell Fedora import succeeded with verified pre-import backup"
    else
        fail "MacShell Fedora import missed files or backup"
    fi
else
    fail "veldra-macshell import exited non-zero"
fi

# Test MacShell doctor runs cleanly without crashing
if VELDRA_MACSHELL_HOME="$FAKE_HOME" ./bin/veldra-macshell doctor >/dev/null 2>&1; then
    pass "veldra-macshell doctor executes cleanly"
else
    fail "veldra-macshell doctor crashed"
fi

if grep -q "qt6-multimedia-ffmpeg" bin/veldra-macshell && \
   grep -q "check_quickshell_qt_abi" bin/veldra-macshell && \
   [ -f etc/pacman.d/hooks/90-veldra-quickshell-qt.hook ]; then
    pass "MacShell includes qt6-multimedia-ffmpeg, Qt6 ABI check, and pacman Qt6 hook"
else
    fail "MacShell missing qt6-multimedia-ffmpeg or Qt6 ABI protection"
fi

if grep -q "VeldraRoot" bootstrap/rootfs/home/veldra/.bash_profile && \
   grep -q "efibootmgr" bin/veldra-install && \
   ! grep -q "mirror.yandex.ru" bootstrap/rootfs/etc/pacman.d/mirrorlist 2>/dev/null; then
    pass "Post-install boot protection, UEFI BootOrder, and clean mirrorlist verified"
else
    fail "Missing post-install boot guard or mirrorlist cleanup"
fi

# 4. Systemd sandboxing verification for veldra-daemon.service
echo -e "\n--- [4/6] Systemd Sandboxing & Daemon Verification ---"
if grep -q "NoNewPrivileges=yes" etc/systemd/system/veldra-daemon.service && \
   grep -q "PrivateNetwork=yes" etc/systemd/system/veldra-daemon.service && \
   grep -q "ProtectHome=yes" etc/systemd/system/veldra-daemon.service && \
   grep -q "MemoryDenyWriteExecute=yes" etc/systemd/system/veldra-daemon.service; then
    pass "veldra-daemon.service includes systemd sandboxing directives"
else
    fail "veldra-daemon.service missing sandboxing directives"
fi

if ./target/release/veldra-daemon --once --dry-run >/dev/null 2>&1; then
    pass "veldra-daemon --once --dry-run executes cleanly"
else
    fail "veldra-daemon --once --dry-run failed"
fi

# 5. Chaos Test: Interrupted Btrfs Rollback (power failure simulation) + veldra-rescue fix-btrfs
echo -e "\n--- [5/6] Chaos Test: Power-Fail Mid-Btrfs-Rollback & Recovery ---"
if [ "$EUID" -eq 0 ] && command -v mkfs.btrfs >/dev/null 2>&1; then
    BTRFS_IMG=$(mktemp /tmp/veldra-chaos-btrfs.XXXXXX.img)
    BTRFS_MNT=$(mktemp -d /tmp/veldra-chaos-mnt.XXXXXX)
    LOOP_DEV=""
    cleanup_chaos() {
        umount -R "$BTRFS_MNT" 2>/dev/null || true
        [ -n "$LOOP_DEV" ] && losetup -d "$LOOP_DEV" 2>/dev/null || true
        rm -rf "$BTRFS_MNT" "$BTRFS_IMG" "$FAKE_FEDORA" "$FAKE_HOME"
    }
    trap cleanup_chaos EXIT

    truncate -s 512M "$BTRFS_IMG"
    mkfs.btrfs -q "$BTRFS_IMG"
    LOOP_DEV=$(losetup --find --show "$BTRFS_IMG")
    mount "$LOOP_DEV" "$BTRFS_MNT"
    btrfs subvolume create "$BTRFS_MNT/@" >/dev/null
    btrfs subvolume create "$BTRFS_MNT/@home" >/dev/null
    btrfs subvolume create "$BTRFS_MNT/@snapshots" >/dev/null
    echo "SURVIVED_DATA" > "$BTRFS_MNT/@home/important.txt"
    echo "GOOD_ROOT" > "$BTRFS_MNT/@/version"
    # Simulate power failure right after mv @ -> @snapshots/pre-rollback (so @ is MISSING!)
    mv "$BTRFS_MNT/@" "$BTRFS_MNT/@snapshots/2026-12-02_19-00-00_pre-rollback"
    umount "$BTRFS_MNT"

    # Now run veldra-rescue fix-btrfs to recover missing @
    if ./bin/veldra-rescue fix-btrfs "$LOOP_DEV" >/dev/null 2>&1; then
        mount "$LOOP_DEV" "$BTRFS_MNT"
        if [ -f "$BTRFS_MNT/@/version" ] && [ "$(cat "$BTRFS_MNT/@/version")" = "GOOD_ROOT" ] && \
           [ "$(cat "$BTRFS_MNT/@home/important.txt")" = "SURVIVED_DATA" ]; then
            pass "veldra-rescue fix-btrfs recovered missing @ after simulated power loss (with @home intact)"
        else
            fail "veldra-rescue fix-btrfs did not restore expected files"
        fi
        umount "$BTRFS_MNT"
    else
        fail "veldra-rescue fix-btrfs exited non-zero"
    fi
else
    echo "[SKIP] Run with sudo to execute loopback Btrfs chaos recovery test"
fi

# 6. Native DKMS AIC8800 verification in bootstrap/rootfs (if rootfs present)
echo -e "\n--- [6/6] Native Kernel + AIC8800 DKMS Verification in bootstrap/rootfs ---"
if [ -d bootstrap/rootfs/usr/lib/modules ]; then
    FOUND_KERNELS=0
    for kdir in bootstrap/rootfs/usr/lib/modules/*; do
        [ -d "$kdir/build" ] || continue
        kver=$(basename "$kdir")
        FOUND_KERNELS=$((FOUND_KERNELS + 1))
        if ls "$kdir/updates/dkms/aic8800_fdrv.ko"* "$kdir/updates/dkms/aic_load_fw.ko"* "$kdir/updates/dkms/aic_zlp_quirk.ko"* >/dev/null 2>&1 && \
           grep -q "vA69Cp8D80" "$kdir/modules.alias" && grep -q "vA69Cp8D81" "$kdir/modules.alias"; then
            pass "DKMS aic8800 (3 modules + 8d80/8d81 aliases) verified for native kernel ${kver}"
        else
            fail "Missing DKMS aic8800 modules/aliases for ${kver}"
        fi
    done
    [ "$FOUND_KERNELS" -ge 2 ] && pass "Both main and fallback LTS native kernels verified (${FOUND_KERNELS} kernels)" || fail "Expected >= 2 native kernels in rootfs"
fi

if ./bin/veldra-drivers scan >/dev/null 2>&1 && ./bin/veldra-drivers status >/dev/null 2>&1 && ./bin/veldra-drivers missing >/dev/null 2>&1; then
    pass "veldra-drivers (scan, status, missing) execute cleanly on live hardware"
else
    fail "veldra-drivers failed live execution"
fi

echo ""
echo "================================================================"
echo "  SUMMARY: ${PASS} passed, ${FAIL} failed"
echo "================================================================"
[ "$FAIL" -eq 0 ]
