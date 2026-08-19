#!/bin/bash
# Veldra Linux — Run installed disk VM
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
DISK="${SCRIPT_DIR}/veldra-disk.qcow2"

if [ ! -f "$DISK" ]; then
    echo "Disk not found: $DISK"
    exit 1
fi

OVMF=""
for candidate in \
    /usr/share/edk2/ovmf/OVMF_CODE.fd \
    /usr/share/OVMF/OVMF_CODE.fd \
    /usr/share/ovmf/OVMF.fd \
    /usr/share/qemu/OVMF.fd; do
    if [ -f "$candidate" ]; then
        OVMF="$candidate"
        break
    fi
done

if [ -z "$OVMF" ]; then
    echo "OVMF firmware not found."
    exit 1
fi

echo "Starting Veldra Linux from installed disk..."
qemu-system-x86_64 \
    -enable-kvm \
    -m 6G \
    -smp 4 \
    -bios "$OVMF" \
    -drive file="$DISK",format=qcow2,if=virtio \
    -vga virtio \
    -display gtk \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0
