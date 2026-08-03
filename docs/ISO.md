# Veldra Linux — Live ISO Specification

## Overview

Veldra Linux provides a hybrid BIOS/UEFI bootable Live ISO built with `isolinux` (BIOS), `GRUB` (UEFI), `squashfs` (compressed rootfs), and a lightweight custom `initramfs`.

## File Structure

```
iso/
├── build-iso.sh       # Main ISO assembly script
├── test-qemu.sh        # QEMU launcher for UEFI / BIOS testing
├── init               # Live initramfs init script (PID 1)
├── veldra-install     # Text-based system installer
├── .gitignore         # Ignores work/ and *.iso artifacts
└── work/              # Temporary build directory (git-ignored)
```

## ISO Layout

```
/
├── boot/
│   ├── vmlinuz          # Linux kernel
│   ├── initramfs.img    # Live boot initramfs (cpio.gz)
│   ├── efi.img          # FAT12 EFI system partition image
│   └── grub/
│       └── grub.cfg     # GRUB configuration (UEFI)
├── isolinux/
│   ├── isolinux.bin     # ISOLINUX bootloader (BIOS)
│   ├── isolinux.cfg     # ISOLINUX configuration
│   └── *.c32            # SYSLINUX modules (vesamenu, reboot, etc.)
├── EFI/
│   └── BOOT/
│       └── BOOTX64.EFI  # GRUB x86_64 EFI binary
└── live/
    └── veldra.sfs       # Compressed ZSTD Squashfs rootfs (~790MB)
```

## Boot Sequence

1. **Bootloader**: 
   - UEFI: GRUB loads `/boot/vmlinuz` and `/boot/initramfs.img`
   - BIOS: ISOLINUX loads `/boot/vmlinuz` and `/boot/initramfs.img`
2. **Initramfs Execution** (`/init`):
   - Mounts `/proc`, `/sys`, `/dev`, `/dev/pts`, `/dev/shm`
   - Loads essential kernel modules (`loop`, `squashfs`, `overlay`, `isofs`, `sr_mod`, `virtio`)
   - Scans block devices for label `VELDRA_LIVE` or ISO media
   - Mounts `/live/veldra.sfs` to `/mnt/root`
   - Sets up OverlayFS (`tmpfs` upperdir + `squashfs` lowerdir)
   - Performs `switch_root` to `/sbin/init` (OpenRC)
3. **Live System**:
   - Boots directly to OpenRC default runlevel in Live mode
   - Default user: `veldra` (password: `veldra`), root (password: `veldra`)
   - Includes `vapp`, `vld`, and `veldra-install`

## Building

```bash
# Requirements: xorriso, squashfs-tools, syslinux, grub2-tools, mtools, busybox
sudo bash iso/build-iso.sh
```

## Testing

```bash
# Boot in UEFI mode (default)
bash iso/test-qemu.sh

# Boot in BIOS mode
bash iso/test-qemu.sh --bios
```
