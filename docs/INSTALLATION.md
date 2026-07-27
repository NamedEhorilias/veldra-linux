# Veldra Linux — Installation Guide

> **Status**: [PLANNED] — Installer tools are not yet implemented. This document
> describes the intended installation flow. Everything below is a design
> specification, not working code.

## Overview

Veldra Linux is installed manually from a live ISO environment using a small set
of CLI tools. The process is similar to Arch Linux but uses Veldra-specific tools
that provide clearer feedback and safety checks.

**Expected time**: 15–30 minutes for an experienced user on a fast machine.

**Requirements**:
- x86_64 CPU (64-bit, SSE2 minimum)
- 2 GB RAM minimum (4 GB recommended)
- 20 GB disk space (50 GB+ for a comfortable graphical install)
- UEFI firmware (BIOS support is planned but not guaranteed)
- Network connection (wired recommended for initial setup)

## Live Environment

Boot the Veldra ISO. You will land at a text console login prompt.

```
Veldra Linux Live (x86_64)
Kernel: 6.x.y-veldra

veldra-live login: _
```

Log in as `root` (no password in live environment).

Type `veldra-help` to see a quick reference.

## Step 1 — Network

### Wired (automatic DHCP)

Most wired connections come up automatically. Verify:

```bash
veldra-net status
```

If not connected:

```bash
veldra-net connect --dhcp eth0
```

### Wi-Fi

```bash
veldra-net scan                      # List available networks
veldra-net connect "MyNetwork"       # Prompts for password
veldra-net connect "MyNetwork" --password "secret"
veldra-net status                    # Verify connection
```

### Verify Connectivity

```bash
ping -c 3 veldra.org
```

## Step 2 — Disk Preparation

> ⚠️ **`veldra-disk` will not format anything without explicit confirmation.**
> It shows you the target disk and asks you to type the disk model to confirm.

### View Available Disks

```bash
veldra-disk list
```

Example output:

```
DEVICE          MODEL                    SIZE    TYPE
/dev/nvme0n1    Samsung SSD 980 Pro     500 GB  NVMe SSD
/dev/sda        WDC WD10EZEX            1.0 TB  HDD
/dev/sdb        SanDisk USB 3.0          32 GB  USB (this is the live USB — do not use)
```

### Prepare Disk (GPT + UEFI)

```bash
veldra-disk prepare /dev/nvme0n1
```

This command will:
1. Show the current partition layout
2. Propose a layout (EFI 512 MB + swap 4 GB + root remainder)
3. Ask you to confirm by typing the disk model: `Samsung SSD 980 Pro`
4. Create GPT partition table
5. Create and format partitions

Default layout:
```
/dev/nvme0n1p1    512 MB    FAT32    EFI System Partition
/dev/nvme0n1p2    [RAM×2]   swap     Swap partition (or swapfile on root)
/dev/nvme0n1p3    rest      Btrfs    Root filesystem
```

### Custom Layout

```bash
veldra-disk prepare /dev/nvme0n1 --manual
```

Manual mode opens an interactive partition editor. The installer will validate that
you have at minimum an EFI partition and a root partition before proceeding.

### Filesystem Options

```bash
# Default: Btrfs (recommended — supports snapshots for rollback)
veldra-disk prepare /dev/nvme0n1

# Alternative: ext4 (simpler, no snapshot support)
veldra-disk prepare /dev/nvme0n1 --fs ext4
```

### Btrfs Subvolume Layout

When using Btrfs, `veldra-disk` creates the following subvolume layout:

```
@           →  /            (root)
@home       →  /home        (user data)
@snapshots  →  /.snapshots  (system snapshots)
@var        →  /var         (logs, databases)
```

This layout allows:
- Rolling back the root without affecting home
- Creating snapshots before `vld upgrade`
- Mounting subvolumes separately

## Step 3 — Install Base System

```bash
veldra-install /mnt
```

This command:
1. Mounts the target partitions under `/mnt` (prompts if not already mounted)
2. Downloads the base system package set
3. Installs packages into `/mnt`
4. Does **not** configure the system yet (that is `veldra-config`)

Progress is shown with package names and download speeds.

If installation fails partway through, re-running `veldra-install /mnt` is safe —
it resumes from where it left off.

### What Gets Installed

The base set includes:
- Linux kernel
- glibc (with 32-bit multilib)
- OpenRC init
- BusyBox (initramfs)
- Essential system utilities (coreutils, util-linux, bash, etc.)
- `vld` package manager
- `vsvc` service manager frontend
- `vapp` graphical session launcher
- Fastfetch
- Networking tools (NetworkManager, iwd)
- nftables firewall

It does **not** include:
- Desktop environments
- Graphical runtime
- Browsers or user applications
- Development tools

## Step 4 — System Configuration

```bash
veldra-config /mnt
```

This is an interactive configuration step that sets:

| Setting | Prompt |
|---|---|
| Hostname | `Enter hostname:` |
| Timezone | Interactive list (e.g., `Europe/Berlin`) |
| Locale | Interactive list (e.g., `en_US.UTF-8`) |
| Keyboard layout | Interactive list |
| Root password | Prompted twice |

All settings can be changed later:

```bash
# Hostname
hostnamectl set-hostname newname

# Timezone
ln -sf /usr/share/zoneinfo/Europe/Berlin /etc/localtime

# Locale
veldra-config locale en_US.UTF-8
```

## Step 5 — Create User

```bash
veldra-user create /mnt
```

Prompts:
```
Username: alice
Full name (optional): Alice Smith
Password: [hidden]
Confirm password: [hidden]

Add to groups:
  [x] wheel    (sudo/doas access)
  [x] seat     (graphical session access via seatd)
  [x] audio    (direct audio device access)
  [x] video    (GPU access)
  [ ] dialout  (serial ports)

Create home directory: /home/alice

Confirm? [y/N] y
```

`veldra-user` sets up:
- Standard home directory (`/home/username`)
- Default shell (`/bin/bash`)
- `doas` or `sudo` access (wheel group)
- XDG base directories

## Step 6 — Bootloader

```bash
veldra-boot install /mnt
```

Default bootloader: **Limine** (UEFI).

This command:
1. Detects the EFI partition
2. Installs Limine to the EFI partition
3. Generates a boot entry for Veldra Linux
4. Sets Veldra as the default boot entry

Output:
```
Installing Limine bootloader...
EFI partition: /dev/nvme0n1p1
Mounting EFI at /mnt/boot/efi...
Installing Limine EFI application...
Generating boot configuration...

Boot entry created:
  Name:    Veldra Linux
  Kernel:  /boot/vmlinuz-6.x.y-veldra
  Initrd:  /boot/initramfs-6.x.y-veldra.img
  Options: root=UUID=... rootfstype=btrfs rootflags=subvol=@ rw quiet

Bootloader installed successfully.
```

### GRUB (Optional)

If you need GRUB for dual-boot or legacy BIOS:

```bash
veldra-boot install /mnt --bootloader grub
```

## Step 7 — Reboot

```bash
reboot
```

Remove the installation USB when the system starts shutting down.

## First Boot

After reboot you will see the Limine boot menu for 3 seconds, then the system
boots into Veldra Linux and displays a TTY login prompt.

```
Veldra Linux 0.1.0 (x86_64)

yourhostname login: _
```

Log in with the user you created in Step 5.

### First Boot Checklist

```bash
# Update package database and upgrade
vld update
vld upgrade

# Verify init system
vsvc list

# Check network
veldra-net status

# Check system info
fastfetch
```

## Post-Installation: Graphical Runtime

To run graphical applications from the TTY without a desktop environment:

```bash
vld install veldra-graphical-runtime
vsvc enable seatd
vsvc start seatd

# Test with a graphical app
vld install foot        # Minimal terminal
vapp run foot
```

## Post-Installation: Desktop Environment

```bash
# Choose one:
veldra-desktop install gnome
veldra-desktop install kde
veldra-desktop install hyprland

# Then enable the display manager:
vsvc enable gdm          # for GNOME
vsvc enable sddm         # for KDE
```

On next boot you will see a graphical login screen.

## Troubleshooting

### System Does Not Boot

1. Boot the live ISO
2. Mount the installed system: `veldra-disk mount /dev/nvme0n1p3 /mnt`
3. Check logs: `cat /mnt/var/log/boot.log`
4. Reinstall bootloader: `veldra-boot install /mnt`

### No Network After Boot

```bash
vsvc start NetworkManager
veldra-net status
veldra-net connect
```

### vld Cannot Download Packages

```bash
# Check DNS
ping 1.1.1.1           # If this works but domains don't, it's DNS
ping veldra.org

# Try different mirror
vld repo mirror select
```

### Display Does Not Work With vapp

```bash
vapp doctor            # Shows what's missing
vld install veldra-graphical-runtime
vsvc start seatd
```

## Testing the Installation in QEMU

> Do not test the installer on a real disk. Use QEMU with a virtual disk image.

```bash
# Create a 20 GB virtual disk
qemu-img create -f qcow2 veldra-test.qcow2 20G

# Boot the ISO in QEMU with UEFI
qemu-system-x86_64 \
  -m 2G \
  -cpu host \
  -enable-kvm \
  -bios /usr/share/edk2/ovmf/OVMF_CODE.fd \
  -cdrom veldra-0.1.0-x86_64.iso \
  -drive file=veldra-test.qcow2,format=qcow2 \
  -boot d \
  -serial stdio
```

Then follow the installation steps normally.
