#!/bin/bash
# enter-chroot.sh — Enter the Veldra Linux bootstrap chroot
# Usage: sudo ./bootstrap/enter-chroot.sh [command]
# Without command: opens an interactive bash shell

set -e
ROOTFS="$(dirname "$0")/rootfs"
ROOTFS="$(realpath "$ROOTFS")"

if [ "$(id -u)" != "0" ]; then
    echo "error: chroot requires root. Run with sudo." >&2
    exit 1
fi

echo "Mounting virtual filesystems..."
mount -t proc  none   "$ROOTFS/proc"
mount -t sysfs none   "$ROOTFS/sys"
mount -o bind  /dev   "$ROOTFS/dev"
mount -t devpts devpts "$ROOTFS/dev/pts"

cleanup() {
    echo "Unmounting virtual filesystems..."
    umount -l "$ROOTFS/dev/pts" 2>/dev/null || true
    umount -l "$ROOTFS/dev"     2>/dev/null || true
    umount -l "$ROOTFS/sys"     2>/dev/null || true
    umount -l "$ROOTFS/proc"    2>/dev/null || true
}
trap cleanup EXIT

# Copy resolv.conf for network access inside chroot
cp /etc/resolv.conf "$ROOTFS/etc/resolv.conf"

CMD="${1:-/bin/bash}"
echo "Entering Veldra Linux bootstrap chroot..."
echo ""
chroot "$ROOTFS" "$CMD" "${@:2}"
