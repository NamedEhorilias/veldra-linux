#!/bin/bash
# Veldra Linux — Live ISO build script
# Produces a hybrid BIOS/UEFI bootable ISO.
#
# Requirements:
#   - xorriso, mksquashfs (squashfs-tools)
#   - syslinux (for BIOS: isolinux.bin, isohdpfx.bin, ldlinux.c32)
#   - grub2-mkimage or prebuilt GRUB EFI image (for UEFI)
#   - mkfs.fat, mcopy, mmd (mtools) — for EFI system partition
#   - Linux kernel + modules
#
# Usage:
#   bash iso/build-iso.sh [--no-clean]
#
set -euo pipefail

# ---- Configuration ----
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(dirname "$SCRIPT_DIR")"
VELDRA_VERSION="$(tr -d '[:space:]' < "${PROJECT_DIR}/version" 2>/dev/null || echo "0.2.0")"
ROOTFS="${PROJECT_DIR}/bootstrap/rootfs"
ISO_WORK="${PROJECT_DIR}/iso/work"
ISO_OUT="${PROJECT_DIR}/iso/veldra-${VELDRA_VERSION}-live-amd64.iso"

# Prefer native Veldra kernel installed in bootstrap/rootfs (never mix host Fedora kernel!)
NATIVE_KVER="$(find "${ROOTFS}/usr/lib/modules" -maxdepth 1 -mindepth 1 -type d ! -name '*.fc*' -printf '%f\n' 2>/dev/null | grep -v 'lts' | sort -V | tail -n 1 || true)"
if [ -n "$NATIVE_KVER" ] && [ -f "${ROOTFS}/boot/vmlinuz-linux" ]; then
    KERNEL_VERSION="$NATIVE_KVER"
    HOST_KERNEL="${ROOTFS}/boot/vmlinuz-linux"
    HOST_MODULES="${ROOTFS}/usr/lib/modules/${KERNEL_VERSION}"
    USE_NATIVE_KERNEL=1
else
    KERNEL_VERSION="$(uname -r)"
    HOST_KERNEL="/boot/vmlinuz-${KERNEL_VERSION}"
    HOST_MODULES="/lib/modules/${KERNEL_VERSION}"
    USE_NATIVE_KERNEL=0
fi

VOLUME_ID="VELDRA_LIVE"

# Colors
RED='\033[0;31m'
GREEN='\033[0;32m'
CYAN='\033[0;36m'
BOLD='\033[1m'
NC='\033[0m'

info()  { echo -e "${CYAN}[build]${NC} $*"; }
ok()    { echo -e "${GREEN}[  ok ]${NC} $*"; }
fail()  { echo -e "${RED}[fail]${NC} $*"; exit 1; }

# ---- Preflight checks ----
info "Veldra Linux Live ISO builder"
echo "============================================="

for cmd in mksquashfs xorriso grub2-mkimage mkfs.fat mcopy mmd; do
    command -v "$cmd" >/dev/null 2>&1 || fail "Missing: $cmd"
done

[ -d "$ROOTFS" ]       || fail "Rootfs not found at $ROOTFS"
[ -f "$HOST_KERNEL" ]  || fail "Host kernel not found: $HOST_KERNEL"
[ -d "$HOST_MODULES" ] || fail "Kernel modules not found: $HOST_MODULES"

ok "All dependencies satisfied"
info "Kernel: ${KERNEL_VERSION}"
info "Rootfs: ${ROOTFS}"

# ---- Clean previous build ----
if [ "${1:-}" != "--no-clean" ]; then
    info "Cleaning previous build..."
    sudo rm -rf "$ISO_WORK"
fi
mkdir -p "$ISO_WORK"/{live,boot/grub,isolinux,EFI/BOOT}

# ---- Step 1: Verify kernel and modules in rootfs ----
info "Step 1: Preparing kernel and modules..."

if [ "$USE_NATIVE_KERNEL" -eq 1 ]; then
    sudo ln -sf "vmlinuz-linux" "${ROOTFS}/boot/vmlinuz"
    sudo depmod -b "${ROOTFS}" "${KERNEL_VERSION}" 2>/dev/null || true
    ok "  Using native Veldra kernel ${KERNEL_VERSION} with DKMS modules"
else
    sudo cp "$HOST_KERNEL" "${ROOTFS}/boot/vmlinuz-${KERNEL_VERSION}"
    sudo chmod 644 "${ROOTFS}/boot/vmlinuz-${KERNEL_VERSION}"
    sudo ln -sf "vmlinuz-${KERNEL_VERSION}" "${ROOTFS}/boot/vmlinuz"
    if [ ! -d "${ROOTFS}/lib/modules/${KERNEL_VERSION}" ]; then
        info "  Copying kernel modules (~400MB)..."
        sudo mkdir -p "${ROOTFS}/lib/modules/"
        sudo cp -a "$HOST_MODULES" "${ROOTFS}/lib/modules/${KERNEL_VERSION}"
        ok "  Kernel modules copied"
    fi
fi

ok "Kernel ${KERNEL_VERSION} ready in rootfs"

# ---- Step 2: Build initramfs ----
info "Step 2: Building initramfs..."

INITRAMFS_DIR=$(mktemp -d)
trap 'rm -rf "$INITRAMFS_DIR"' EXIT

mkdir -p "$INITRAMFS_DIR"/{bin,sbin,etc,proc,sys,dev,mnt/{media,root,overlay,work,newroot},usr/{bin,sbin,lib},lib,lib64,run,tmp}

# Copy essential busybox-like binaries from rootfs or host
# We need: sh, mount, umount, switch_root, sleep, cat, ls, mkdir, ln
# Use busybox if available, otherwise copy individual binaries
if [ -f "${ROOTFS}/bin/busybox" ]; then
    sudo cp "${ROOTFS}/bin/busybox" "${INITRAMFS_DIR}/bin/busybox"
    BUSYBOX="${INITRAMFS_DIR}/bin/busybox"
elif command -v busybox >/dev/null 2>&1; then
    cp "$(command -v busybox)" "${INITRAMFS_DIR}/bin/busybox"
    BUSYBOX="${INITRAMFS_DIR}/bin/busybox"
else
    # No busybox — copy individual static binaries from host/rootfs
    info "  No busybox found, installing it..."
    if command -v dnf >/dev/null 2>&1; then
        echo '1234' | sudo -S dnf install -y busybox 2>&1 | tail -5
        cp "$(command -v busybox)" "${INITRAMFS_DIR}/bin/busybox"
        BUSYBOX="${INITRAMFS_DIR}/bin/busybox"
    else
        fail "Cannot find or install busybox. Please install it."
    fi
fi

# Create busybox symlinks
for applet in sh mount umount switch_root sleep cat ls mkdir ln seq awk grep find insmod modprobe rm rmdir mknod losetup; do
    ln -sf /bin/busybox "${INITRAMFS_DIR}/bin/${applet}" 2>/dev/null || true
    ln -sf /bin/busybox "${INITRAMFS_DIR}/sbin/${applet}" 2>/dev/null || true
done
ln -sf /bin/busybox "${INITRAMFS_DIR}/sbin/mount" 2>/dev/null || true

ok "  Busybox installed in initramfs"

# Copy our custom init
cp "${SCRIPT_DIR}/init" "${INITRAMFS_DIR}/init"
chmod 755 "${INITRAMFS_DIR}/init"

# Copy kernel modules needed for boot
MODS_DEST="${INITRAMFS_DIR}/lib/modules/${KERNEL_VERSION}/kernel"
mkdir -p "$MODS_DEST"

info "  Copying essential kernel modules..."
# Copy squashfs, overlay, loop, iso9660, virtio, sr_mod modules from host kernel
for mod_pattern in \
    kernel/fs/squashfs \
    kernel/fs/overlayfs \
    kernel/fs/isofs \
    kernel/fs/fat \
    kernel/fs/vfat \
    kernel/fs/nls \
    kernel/drivers/block/loop.ko* \
    kernel/drivers/cdrom \
    kernel/drivers/scsi/sr_mod.ko* \
    kernel/drivers/scsi/sd_mod.ko* \
    kernel/drivers/scsi/scsi_mod.ko* \
    kernel/drivers/scsi/sg.ko* \
    kernel/drivers/ata \
    kernel/drivers/usb/host \
    kernel/drivers/usb/storage \
    kernel/drivers/usb/core \
    kernel/drivers/usb/common \
    kernel/drivers/hid \
    kernel/drivers/nvme \
    kernel/drivers/virtio \
    kernel/drivers/block/virtio_blk.ko* \
    kernel/drivers/scsi/virtio_scsi.ko* \
    kernel/drivers/net/virtio_net.ko* \
    kernel/drivers/pci \
    ; do
    for f in ${HOST_MODULES}/${mod_pattern}; do
        if [ -e "$f" ]; then
            rel="${f#${HOST_MODULES}/}"
            dest="${INITRAMFS_DIR}/lib/modules/${KERNEL_VERSION}/${rel}"
            mkdir -p "$(dirname "$dest")"
            cp -a "$f" "$dest"
        fi
    done
done

# Copy modules.dep and related index files
for f in modules.dep modules.dep.bin modules.alias modules.alias.bin \
         modules.symbols modules.symbols.bin modules.builtin \
         modules.builtin.bin modules.order modules.builtin.modinfo; do
    [ -f "${HOST_MODULES}/${f}" ] && cp "${HOST_MODULES}/${f}" \
        "${INITRAMFS_DIR}/lib/modules/${KERNEL_VERSION}/" 2>/dev/null || true
done

# Decompress any compressed kernel modules (.ko.xz / .ko.zst) so busybox can load them
info "  Decompressing kernel modules for initramfs..."
find "${INITRAMFS_DIR}/lib/modules" -name "*.ko.xz" -exec unxz {} + 2>/dev/null || true
find "${INITRAMFS_DIR}/lib/modules" -name "*.ko.zst" -exec zstd -d --rm {} + 2>/dev/null || true

info "  Regenerating modules.dep for initramfs..."
# Copy initramfs version file (single source of truth)
cp "${PROJECT_DIR}/version" "${INITRAMFS_DIR}/etc/veldra-version" 2>/dev/null || echo "${VELDRA_VERSION}" > "${INITRAMFS_DIR}/etc/veldra-version"

depmod -b "${INITRAMFS_DIR}" "${KERNEL_VERSION}"

ok "  Kernel modules decompressed and indexed"

# Ensure modprobe is linked to busybox in initramfs
ln -sf /bin/busybox "${INITRAMFS_DIR}/sbin/modprobe" 2>/dev/null || true
ln -sf /bin/busybox "${INITRAMFS_DIR}/bin/modprobe" 2>/dev/null || true

# Build the initramfs cpio archive
info "  Compressing initramfs..."
(cd "$INITRAMFS_DIR" && find . -print0 | cpio --null -o -H newc 2>/dev/null | gzip -9) \
    > "${ISO_WORK}/boot/initramfs.img"

INITRAMFS_SIZE=$(du -sh "${ISO_WORK}/boot/initramfs.img" | awk '{print $1}')
ok "  Initramfs built: ${INITRAMFS_SIZE}"

# ---- Step 3: Copy kernel to ISO ----
info "Step 3: Copying kernel to ISO layout..."
sudo cp "${HOST_KERNEL}" "${ISO_WORK}/boot/vmlinuz"
sudo chmod 644 "${ISO_WORK}/boot/vmlinuz"
ok "Kernel copied"

info "Step 4: Building squashfs from rootfs (-all-root for strict UID 0 system files)..."
info "  This takes ~1 minute..."

sudo chmod 4755 "${ROOTFS}/bin/mount" "${ROOTFS}/bin/umount" "${ROOTFS}/usr/bin/sudo" 2>/dev/null || true
sudo chmod 440 "${ROOTFS}/etc/sudoers" 2>/dev/null || true

sudo mksquashfs "$ROOTFS" "${ISO_WORK}/live/veldra.sfs" \
    -all-root \
    -comp zstd -Xcompression-level 9 \
    -e opt/rust-bin-* \
    -e var/db/pkg \
    -e var/cache \
    -e usr/share/doc \
    -e usr/share/man \
    -e usr/share/info \
    -e usr/share/gtk-doc \
    -e tmp \
    -noappend \
    2>&1 | tail -5

SFS_SIZE=$(du -sh "${ISO_WORK}/live/veldra.sfs" | awk '{print $1}')
ok "Squashfs built: ${SFS_SIZE}"

# ---- Step 5: BIOS boot (isolinux) ----
info "Step 5: Setting up BIOS boot (isolinux)..."

cp /usr/share/syslinux/isolinux.bin "${ISO_WORK}/isolinux/"
cp /usr/share/syslinux/ldlinux.c32  "${ISO_WORK}/isolinux/"

cat > "${ISO_WORK}/isolinux/isolinux.cfg" <<SYSLINUX_CFG
DEFAULT veldra
PROMPT 0
TIMEOUT 50

UI vesamenu.c32

MENU TITLE Veldra Linux ${VELDRA_VERSION}
MENU COLOR border       30;44   #40ffffff #a0000000 std
MENU COLOR title        1;36;44 #9033ccff #a0000000 std
MENU COLOR sel          7;37;40 #e0ffffff #20ffffff all
MENU COLOR unsel        37;44   #50ffffff #a0000000 std
MENU COLOR help         37;40   #c0ffffff #a0000000 std
MENU COLOR timeout_msg  37;40   #80ffffff #00000000 std
MENU COLOR timeout      1;37;40 #c0ffffff #00000000 std

LABEL veldra
    MENU LABEL ^Veldra Linux ${VELDRA_VERSION} (Live)
    MENU DEFAULT
    KERNEL /boot/vmlinuz
    APPEND initrd=/boot/initramfs.img root=LABEL=VELDRA_LIVE quiet loglevel=3 audit=0 vt.global_cursor_default=1 console=ttyS0,115200 console=tty1

LABEL veldra-verbose
    MENU LABEL Veldra Linux ${VELDRA_VERSION} (^Verbose)
    KERNEL /boot/vmlinuz
    APPEND initrd=/boot/initramfs.img root=LABEL=VELDRA_LIVE loglevel=5 audit=0 vt.global_cursor_default=1 console=ttyS0,115200 console=tty1
LABEL local
    MENU LABEL Boot from ^Local Disk (Installed Veldra Linux)
    LOCALBOOT 0x80

LABEL memtest
    MENU LABEL ^Reboot
    COM32 reboot.c32
SYSLINUX_CFG

# Copy additional syslinux modules needed for the menu
for mod in vesamenu.c32 libcom32.c32 libutil.c32 reboot.c32; do
    if [ -f "/usr/share/syslinux/${mod}" ]; then
        cp "/usr/share/syslinux/${mod}" "${ISO_WORK}/isolinux/"
    fi
done

ok "BIOS boot configured (isolinux)"

# ---- Step 6: UEFI boot (GRUB) ----
info "Step 6: Setting up UEFI boot (GRUB)..."

cat > "${ISO_WORK}/boot/grub/grub.cfg" <<GRUB_CFG
set timeout=5
set default=0

insmod all_video
insmod gfxterm

set gfxmode=auto
terminal_output gfxterm

set menu_color_normal=light-cyan/black
set menu_color_highlight=white/dark-gray

menuentry "Veldra Linux ${VELDRA_VERSION} (Live)" --class veldra --class linux {
    linux /boot/vmlinuz root=LABEL=VELDRA_LIVE quiet loglevel=3 audit=0 vt.global_cursor_default=1 console=ttyS0,115200 console=tty1
    initrd /boot/initramfs.img
}

menuentry "Veldra Linux ${VELDRA_VERSION} (Verbose)" --class veldra --class linux {
    linux /boot/vmlinuz root=LABEL=VELDRA_LIVE loglevel=5 audit=0 vt.global_cursor_default=1 console=ttyS0,115200 console=tty1
    initrd /boot/initramfs.img
}

menuentry "Boot from Local Disk (Installed Veldra Linux)" --class harddisk {
    exit
}

menuentry "Reboot" --class reboot {
    reboot
}

menuentry "Shutdown" --class halt {
    halt
}
GRUB_CFG

# Build GRUB EFI image
grub2-mkimage \
    -o "${ISO_WORK}/EFI/BOOT/BOOTX64.EFI" \
    -p /boot/grub \
    -O x86_64-efi \
    part_gpt part_msdos fat iso9660 normal boot linux \
    configfile loopback chain efifwsetup efi_gop \
    efi_uga ls search search_label search_fs_uuid \
    search_fs_file gfxterm gfxterm_background \
    gfxterm_menu test all_video loadenv exfat ext2 \
    squash4 echo reboot halt 2>&1 || {
        # If some modules are missing, try minimal set
        info "  Retrying with minimal module set..."
        grub2-mkimage \
            -o "${ISO_WORK}/EFI/BOOT/BOOTX64.EFI" \
            -p /boot/grub \
            -O x86_64-efi \
            part_gpt fat iso9660 normal boot linux \
            configfile loopback chain efi_gop \
            ls search search_label test all_video \
            echo reboot halt 2>&1
    }

ok "GRUB EFI image built"

# Create EFI system partition image
info "  Creating EFI system partition image..."
EFI_IMG="${ISO_WORK}/boot/efi.img"
# Create a 4MB FAT image
dd if=/dev/zero of="$EFI_IMG" bs=1M count=4 2>/dev/null
mkfs.fat -F 12 "$EFI_IMG" >/dev/null
mmd -i "$EFI_IMG" ::EFI
mmd -i "$EFI_IMG" ::EFI/BOOT
mcopy -o -i "$EFI_IMG" "${ISO_WORK}/EFI/BOOT/BOOTX64.EFI" ::EFI/BOOT/BOOTX64.EFI
mcopy -o -i "$EFI_IMG" "${ISO_WORK}/boot/grub/grub.cfg" ::boot/grub/grub.cfg 2>/dev/null || true

ok "EFI system partition created (4MB)"

# ---- Step 7: Build ISO ----
info "Step 7: Building ISO image..."

xorriso -as mkisofs \
    -o "$ISO_OUT" \
    -V "$VOLUME_ID" \
    -J -r -joliet-long \
    -isohybrid-mbr /usr/share/syslinux/isohdpfx.bin \
    -b isolinux/isolinux.bin \
    -c isolinux/boot.cat \
    -no-emul-boot \
    -boot-load-size 4 \
    -boot-info-table \
    -eltorito-alt-boot \
    -e boot/efi.img \
    -no-emul-boot \
    -isohybrid-gpt-basdat \
    "$ISO_WORK" 2>&1 | tail -10

ISO_SIZE=$(du -sh "$ISO_OUT" | awk '{print $1}')
ok "ISO built: ${ISO_OUT}"
ok "Size: ${ISO_SIZE}"

echo ""
echo "============================================="
echo -e "${GREEN}${BOLD}  Veldra Linux ${VELDRA_VERSION} Live ISO${NC}"
echo -e "  ${CYAN}${ISO_OUT}${NC}"
echo -e "  Size: ${ISO_SIZE}"
echo "============================================="
echo ""
echo "Test with QEMU:"
echo "  bash iso/test-qemu.sh"
echo ""
echo "  # Or manually:"
echo "  qemu-system-x86_64 \\"
echo "    -enable-kvm -m 2G -smp 2 \\"
echo "    -bios /usr/share/edk2/ovmf/OVMF_CODE.fd \\"
echo "    -cdrom ${ISO_OUT}"
