#!/bin/bash
# Veldra Linux — Official QEMU Launcher
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
ISO="${SCRIPT_DIR}/veldra-0.1.0-live-amd64.iso"

if [ ! -f "$ISO" ]; then
    echo "[!] ISO image not found: $ISO"
    echo "[!] Building ISO now..."
    echo '1234' | sudo -S bash "${SCRIPT_DIR}/build-iso.sh"
fi

echo "============================================="
echo "  Launching Veldra Linux 0.1.0 in QEMU"
echo "  ISO: $ISO"
echo "============================================="

qemu-system-x86_64 \
    -enable-kvm \
    -m 2G \
    -smp 2 \
    -cdrom "$ISO" \
    -boot d \
    -vga std \
    -display gtk,gl=on \
    -device virtio-net-pci,netdev=net0 \
    -netdev user,id=net0
