#!/bin/bash
# Veldra Linux — Live ISO test launcher (Boots fresh Live CD)
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ISO="${SCRIPT_DIR}/veldra-0.1.0-live-amd64.iso"
DISK="${SCRIPT_DIR}/veldra-disk.qcow2"

if [ ! -f "$ISO" ]; then
    echo "ISO not found: $ISO"
    echo "Build it first: bash iso/build-iso.sh"
    exit 1
fi

if [ ! -f "$DISK" ]; then
    qemu-img create -f qcow2 "$DISK" 40G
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

echo "Booting Veldra Live ISO installer (Priority: CD-ROM)..."
qemu-system-x86_64 \
    -enable-kvm \
    -m 6G \
    -smp 4 \
    -bios "$OVMF" \
    -drive file="$ISO",media=cdrom,if=none,id=cdrom0,readonly=on \
    -device ide-cd,drive=cdrom0,bootindex=1 \
    -drive file="$DISK",format=qcow2,if=none,id=disk0 \
    -device virtio-blk-pci,drive=disk0,bootindex=2 \
    -vga virtio \
    -display gtk \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0
