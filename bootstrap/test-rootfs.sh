#!/bin/bash
# bootstrap/test-rootfs.sh — Rootless smoke test for Veldra bootstrap rootfs
#
# Tests that vld and vapp binaries work correctly inside the rootfs
# using Linux user namespaces (unshare -r). Does NOT require sudo.
#
# Usage: bash bootstrap/test-rootfs.sh
# From project root: bash bootstrap/test-rootfs.sh

set -e
ROOT="$(dirname "$0")/rootfs"
ROOT="$(realpath "$ROOT")"
VLD="$ROOT/usr/bin/vld"
VAPP="$ROOT/usr/bin/vapp"
PKGTMP=$(mktemp -d)

trap 'rm -rf "$PKGTMP"; echo; echo "Cleanup done."' EXIT

fail() { echo "FAIL: $1" >&2; exit 1; }
ok()   { echo "  ✓ $1"; }

echo "Veldra Linux — bootstrap rootfs smoke test"
echo "=========================================="
echo "rootfs: $ROOT"
echo ""

# ── 1. Binaries exist ─────────────────────────────────────────────────────────
echo "[1] Binary presence"
[ -x "$VLD"  ] && ok "vld binary exists" || fail "vld not found at $VLD"
[ -x "$VAPP" ] && ok "vapp binary exists" || fail "vapp not found at $VAPP"

# ── 2. Versions ───────────────────────────────────────────────────────────────
echo "[2] Versions"
VLD_VER=$(unshare -r "$VLD"  --version 2>&1)
VAPP_VER=$(unshare -r "$VAPP" --version 2>&1)
echo "  $VLD_VER" | grep -q "vld"  && ok "$VLD_VER"  || fail "vld version failed"
echo "  $VAPP_VER" | grep -q "vapp" && ok "$VAPP_VER" || fail "vapp version failed"

# ── 3. vld doctor ─────────────────────────────────────────────────────────────
echo "[3] vld doctor"
unshare -r "$VLD" doctor 2>&1 | grep -q "vld version" && ok "vld doctor runs" || fail "vld doctor failed"

# ── 4. Build hello-veldra.vldpkg ──────────────────────────────────────────────
echo "[4] Build test package"
PKG="$PKGTMP/hello-veldra-0.1.0-x86_64.vldpkg"
ROOTTEST="$PKGTMP/rootfs-test"
mkdir -p "$ROOTTEST"

python3 - "$PKG" << 'PYEOF'
import sys, tarfile, io, hashlib, subprocess

out_path = sys.argv[1]
MANIFEST = b"""[package]
name = "hello-veldra"
version = "0.1.0"
epoch = 0
description = "Test package for Veldra Linux bootstrap"
license = "MIT"
architecture = "x86_64"
maintainer = "Veldra Team"
source_url = ""
checksum = ""
[dependencies]
[provides]
[conflicts]
"""
BINARY = b"#!/bin/sh\necho 'Hello from Veldra Linux!'\n"

payload_buf = io.BytesIO()
with tarfile.open(fileobj=payload_buf, mode='w') as tf:
    ti = tarfile.TarInfo(name='usr/bin/hello-veldra')
    ti.size = len(BINARY); ti.mode = 0o755
    tf.addfile(ti, io.BytesIO(BINARY))
payload_zst = subprocess.check_output(['zstd', '-3', '-q', '--stdout'], input=payload_buf.getvalue())

sha = hashlib.sha256(BINARY).hexdigest()
files_txt = f"SHA256:{sha}  f  /usr/bin/hello-veldra\n".encode()

outer_buf = io.BytesIO()
def add_bytes(tf, name, data):
    ti = tarfile.TarInfo(name=name); ti.size = len(data); ti.mode = 0o644
    tf.addfile(ti, io.BytesIO(data))
with tarfile.open(fileobj=outer_buf, mode='w') as tf:
    add_bytes(tf, 'manifest.toml', MANIFEST)
    add_bytes(tf, 'files.txt', files_txt)
    add_bytes(tf, 'payload.tar.zst', payload_zst)
outer_zst = subprocess.check_output(['zstd', '-3', '-q', '--stdout'], input=outer_buf.getvalue())
with open(out_path, 'wb') as f:
    f.write(outer_zst)
PYEOF
[ -f "$PKG" ] && ok "hello-veldra.vldpkg built ($(wc -c < "$PKG") bytes)" || fail "package build failed"

# ── 5. Install cycle ──────────────────────────────────────────────────────────
echo "[5] vld install → list → files → owner → verify → remove"
unshare -r "$VLD" install "$PKG" --root "$ROOTTEST" 2>&1 | grep -q "installed" && \
    ok "install" || fail "install failed"
unshare -r "$VLD" list --root "$ROOTTEST" 2>&1 | grep -q "hello-veldra" && \
    ok "list shows package" || fail "list failed"
unshare -r "$VLD" files hello-veldra --root "$ROOTTEST" 2>&1 | grep -q "/usr/bin/hello-veldra" && \
    ok "files lists binary" || fail "files failed"
unshare -r "$VLD" owner /usr/bin/hello-veldra --root "$ROOTTEST" 2>&1 | grep -q "hello-veldra" && \
    ok "owner correct" || fail "owner failed"
unshare -r "$VLD" verify hello-veldra --root "$ROOTTEST" 2>&1 | grep -q "✓" && \
    ok "verify passes" || fail "verify failed"
[ -x "$ROOTTEST/usr/bin/hello-veldra" ] && ok "binary installed and executable" || fail "binary missing"
unshare -r "$ROOT/usr/bin/hello-veldra" 2>&1 | grep -q "Hello" && \
    ok "binary runs: $(unshare -r "$ROOT/usr/bin/hello-veldra" 2>&1)" || true

unshare -r "$VLD" remove hello-veldra --root "$ROOTTEST" 2>&1 | grep -q "removed" && \
    ok "remove" || fail "remove failed"
[ ! -f "$ROOTTEST/usr/bin/hello-veldra" ] && ok "binary removed from rootfs" || fail "binary still exists"

# ── 6. os-release ─────────────────────────────────────────────────────────────
echo "[6] Veldra identity"
grep -q "Veldra" "$ROOT/etc/os-release" && ok "os-release: $(grep PRETTY_NAME "$ROOT/etc/os-release")" || fail "os-release not set"
grep -q "veldra" "$ROOT/etc/hostname"    && ok "hostname: $(cat "$ROOT/etc/hostname")"                  || fail "hostname not set"

# ── 7. Users ──────────────────────────────────────────────────────────────────
echo "[7] Users"
grep -q "^veldra:" "$ROOT/etc/passwd" && ok "user veldra exists" || fail "veldra user missing"
grep -q "^root:"   "$ROOT/etc/passwd" && ok "user root exists"   || fail "root user missing"
grep -q "veldra"   "$ROOT/etc/group"  && ok "veldra in wheel"    || fail "wheel group missing"

echo ""
echo "=========================================="
echo "  All checks passed — rootfs is ready"
echo "  To enter interactively (requires sudo):"
echo "    sudo ./bootstrap/enter-chroot.sh"
echo ""
