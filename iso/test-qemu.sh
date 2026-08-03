#!/bin/bash
# Veldra Linux — QEMU test launcher
# Boots the live ISO in a QEMU VM for testing.
#
# Usage:
#   bash iso/test-qemu.sh [--bios]
#
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ISO="${SCRIPT_DIR}/veldra-0.1.0-live-amd64.iso"

if [ ! -f "$ISO" ]; then
    echo "ISO not found: $ISO"
    echo "Build it first: bash iso/build-iso.sh"
    exit 1
fi

# Default: UEFI mode
if [ "${1:-}" = "--bios" ]; then
    echo "Booting Veldra Linux in BIOS mode..."
    qemu-system-x86_64 \
        -enable-kvm \
        -m 2G \
        -smp 2 \
        -cdrom "$ISO" \
        -boot d \
        -vga virtio \
        -display gtk \
        -device virtio-net-pci,netdev=net0 \
        -netdev user,id=net0
else
    # UEFI mode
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
        echo "OVMF firmware not found. Install edk2-ovmf or use --bios flag."
        exit 1
    fi

    echo "Booting Veldra Linux in UEFI mode..."
    echo "  OVMF: $OVMF"
    echo "  ISO:  $ISO"

    qemu-system-x86_64 \
        -enable-kvm \
        -m 2G \
        -smp 2 \
        -bios "$OVMF" \
        -cdrom "$ISO" \
        -boot d \
        -vga virtio \
        -display gtk \
        -device virtio-net-pci,netdev=net0 \
        -netdev user,id=net0
fi
