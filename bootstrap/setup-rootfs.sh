#!/bin/bash
# bootstrap/setup-rootfs.sh — Download and prepare the Veldra bootstrap rootfs
#
# Uses Gentoo stage3 OpenRC as the build base.
# The stage3 is a temporary bootstrap tool only; it is NOT the Veldra OS.
# No Gentoo branding appears in the resulting rootfs.
#
# Usage: bash bootstrap/setup-rootfs.sh
# Run from the project root.

set -e
cd "$(dirname "$0")"

MIRROR="https://distfiles.gentoo.org/releases/amd64/autobuilds"
ROOTFS="./rootfs"
STAGE3DIR="./stage3"

# ── 1. Find latest stage3 ─────────────────────────────────────────────────────
echo "Fetching latest stage3 filename..."
LATEST_LINE=$(curl -s "$MIRROR/latest-stage3-amd64-openrc.txt" | grep -v '^#' | grep '.tar.xz' | head -1)
DATE=$(echo "$LATEST_LINE" | cut -d/ -f1)
FILE=$(echo "$LATEST_LINE" | cut -d/ -f2 | cut -d' ' -f1)

echo "  Latest: $FILE ($DATE)"

# ── 2. Download ───────────────────────────────────────────────────────────────
mkdir -p "$STAGE3DIR"
if [ -f "$STAGE3DIR/$FILE" ]; then
    echo "  Already downloaded: $STAGE3DIR/$FILE"
else
    echo "Downloading $FILE (~470 MB)..."
    curl -# -L "$MIRROR/$DATE/$FILE" -o "$STAGE3DIR/$FILE"
fi

# ── 3. Verify checksum ────────────────────────────────────────────────────────
echo "Verifying checksum..."
curl -s -L "$MIRROR/$DATE/${FILE}.sha256" -o "$STAGE3DIR/${FILE}.sha256"
(cd "$STAGE3DIR" && sha256sum -c "${FILE}.sha256" 2>/dev/null | grep -q "OK") && \
    echo "  Checksum OK" || { echo "  CHECKSUM FAILED — aborting"; exit 1; }

# ── 4. Extract ────────────────────────────────────────────────────────────────
if [ -d "$ROOTFS/usr" ]; then
    echo "rootfs already extracted at $ROOTFS — skipping extraction"
    echo "  (Delete $ROOTFS to force re-extraction)"
else
    echo "Extracting stage3 (this may take a minute)..."
    mkdir -p "$ROOTFS"
    tar -xpf "$STAGE3DIR/$FILE" \
        --xattrs-include='*.*' \
        --numeric-owner \
        -C "$ROOTFS" 2>&1 | grep -v "Cannot mknod" || true
    echo "  Extracted to $ROOTFS"
fi

# ── 5. Apply Veldra identity ──────────────────────────────────────────────────
echo "Applying Veldra identity..."
rm -f "$ROOTFS/etc/gentoo-release" "$ROOTFS/etc/os-release" "$ROOTFS/etc/lsb-release"

cat > "$ROOTFS/etc/os-release" << 'EOF'
NAME="Veldra Linux"
ID=veldra
ID_LIKE=
VERSION_ID=0.1.0
PRETTY_NAME="Veldra Linux 0.1.0 (bootstrap)"
HOME_URL="https://veldra.org"
BUG_REPORT_URL="https://github.com/veldra/veldra/issues"
ANSI_COLOR="1;36"
EOF

echo "veldra" > "$ROOTFS/etc/hostname"
echo "uninitialized" > "$ROOTFS/etc/machine-id"

# Locale and timezone
echo "en_US.UTF-8 UTF-8" > "$ROOTFS/etc/locale.gen"
cat > "$ROOTFS/etc/locale.conf" << 'EOF'
LANG=en_US.UTF-8
LC_ALL=en_US.UTF-8
EOF
[ -f "$ROOTFS/usr/share/zoneinfo/UTC" ] && cp "$ROOTFS/usr/share/zoneinfo/UTC" "$ROOTFS/etc/localtime"
echo "UTC" > "$ROOTFS/etc/timezone"

# Hosts and fstab
cat > "$ROOTFS/etc/hosts" << 'EOF'
127.0.0.1   localhost
::1         localhost
127.0.1.1   veldra.localdomain veldra
EOF

cat > "$ROOTFS/etc/fstab" << 'EOF'
# /etc/fstab — Veldra Linux
# Fill in UUIDs after disk preparation with veldra-disk
# LABEL=veldra-root  /          btrfs  defaults,compress=zstd  0  1
# LABEL=veldra-efi   /boot/efi  vfat   umask=0077              0  2
tmpfs  /tmp  tmpfs  defaults,nosuid,nodev  0  0
EOF

# ── 6. Remove systemd shims from OpenRC runlevels ─────────────────────────────
rm -f "$ROOTFS/etc/runlevels/boot/systemd-tmpfiles-setup"
rm -f "$ROOTFS/etc/runlevels/sysinit/systemd-tmpfiles-setup-dev"

# Enable networking services
ln -sf /etc/init.d/net.lo  "$ROOTFS/etc/runlevels/default/net.lo"  2>/dev/null || true
ln -sf /etc/init.d/dhcpcd  "$ROOTFS/etc/runlevels/default/dhcpcd"  2>/dev/null || true
ln -sf /etc/init.d/sshd    "$ROOTFS/etc/runlevels/default/sshd"    2>/dev/null || true

# ── 7. libgcc_s.so.1 symlink ──────────────────────────────────────────────────
GCC_LIB=$(find "$ROOTFS/usr/lib/gcc" -name "libgcc_s.so.1" 2>/dev/null | head -1)
if [ -n "$GCC_LIB" ] && [ ! -f "$ROOTFS/lib64/libgcc_s.so.1" ]; then
    cp "$GCC_LIB" "$ROOTFS/lib64/libgcc_s.so.1"
    echo "  Copied libgcc_s.so.1 to /lib64"
fi

# ── 8. Users ──────────────────────────────────────────────────────────────────
grep -q "^veldra:" "$ROOTFS/etc/passwd" || \
    echo "veldra:x:1000:1000:Veldra User:/home/veldra:/bin/bash" >> "$ROOTFS/etc/passwd"
grep -q "^veldra:" "$ROOTFS/etc/group"  || \
    echo "veldra:x:1000:" >> "$ROOTFS/etc/group"
grep -q "^wheel:" "$ROOTFS/etc/group"   || \
    echo "wheel:x:10:root,veldra" >> "$ROOTFS/etc/group"
grep -q "veldra" "$ROOTFS/etc/group" || \
    sed -i 's/^wheel:x:10:root$/wheel:x:10:root,veldra/' "$ROOTFS/etc/group"
mkdir -p "$ROOTFS/home/veldra" && chmod 700 "$ROOTFS/home/veldra"

# Note: Set passwords inside chroot with 'passwd root' and 'passwd veldra'
# Default: root password is "veldra" (dev only), veldra user is locked

VELDRA_HASH=$(python3 -c "import crypt; print(crypt.crypt('veldra', crypt.mksalt(crypt.METHOD_SHA512)))")
python3 - "$ROOTFS/etc/shadow" "$VELDRA_HASH" << 'PYEOF'
import sys
path, h = sys.argv[1], sys.argv[2]
with open(path) as f:
    lines = f.readlines()
out = []
for l in lines:
    if l.startswith('root:'):
        p = l.split(':'); p[1] = h; out.append(':'.join(p))
    else:
        out.append(l)
if not any(l.startswith('veldra:') for l in out):
    out.append(f"veldra:{h}:19569:0:99999:7:::\n")
with open(path, 'w') as f:
    f.writelines(out)
PYEOF

# ── 9. doas, profile, MOTD ────────────────────────────────────────────────────
cat > "$ROOTFS/etc/doas.conf" << 'EOF'
permit nopass :wheel
EOF
chmod 600 "$ROOTFS/etc/doas.conf"

cat > "$ROOTFS/etc/profile.d/veldra.sh" << 'PROFILE'
export LANG="en_US.UTF-8"
export PATH="/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin"
export EDITOR="nano"
PS1='\[\033[01;36m\]\u@\h\[\033[00m\]:\[\033[01;34m\]\w\[\033[00m\]\$ '
if [ "$SHLVL" = "1" ] && [ -z "$VELDRA_GREETED" ]; then
    export VELDRA_GREETED=1
    echo ""
    echo "  Veldra Linux 0.1.0 (bootstrap)"
    echo "  Run 'vld --help' or 'vapp --help' to get started."
    echo ""
fi
PROFILE

cat > "$ROOTFS/etc/motd" << 'EOF'
  Veldra Linux 0.1.0 (bootstrap — Gentoo stage3 base)
  This is a development rootfs. Not for production use.
EOF

# ── 10. Install vld and vapp binaries ─────────────────────────────────────────
PROJECT_ROOT="$(realpath ..)"
if [ -f "$PROJECT_ROOT/target/release/vld" ]; then
    cp "$PROJECT_ROOT/target/release/vld"  "$ROOTFS/usr/bin/vld"
    cp "$PROJECT_ROOT/target/release/vapp" "$ROOTFS/usr/bin/vapp"
    chmod 755 "$ROOTFS/usr/bin/vld" "$ROOTFS/usr/bin/vapp"
    echo "  Installed vld and vapp binaries"
else
    echo "  WARNING: release binaries not found at $PROJECT_ROOT/target/release/"
    echo "  Run 'cargo build --release' first"
fi

# ── 11. Install Fastfetch config ──────────────────────────────────────────────
mkdir -p "$ROOTFS/usr/share/veldra/fastfetch" "$ROOTFS/etc/fastfetch"
[ -f "$PROJECT_ROOT/fastfetch/config.jsonc" ] && \
    cp "$PROJECT_ROOT/fastfetch/config.jsonc"      "$ROOTFS/usr/share/veldra/fastfetch/" && \
    cp "$PROJECT_ROOT/fastfetch/veldra.txt"         "$ROOTFS/usr/share/veldra/fastfetch/" && \
    cp "$PROJECT_ROOT/fastfetch/veldra-small.txt"   "$ROOTFS/usr/share/veldra/fastfetch/" && \
    cp "$PROJECT_ROOT/fastfetch/config.jsonc"       "$ROOTFS/etc/fastfetch/config.jsonc"

echo ""
echo "Bootstrap rootfs ready at: $ROOTFS"
echo ""
echo "Next steps:"
echo "  Test (no sudo):   bash bootstrap/test-rootfs.sh"
echo "  Enter (sudo):     sudo bash bootstrap/enter-chroot.sh"
echo ""
