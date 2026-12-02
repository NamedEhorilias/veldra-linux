# Veldra Linux Security Audit & Architecture (SECURITY.md)

Date: 2026-12-02
Scope: `veldra-daemon`, `vld`, `vapp`, `veldra-install`, `veldra-update`, `veldra-snap`, `veldra-rescue`, `veldra-macshell`, `etc/systemd/`, `etc/udev/`, `bootstrap/rootfs`.

## Findings & Remediations by Severity

### Critical
1. **Predictable temp file in `/tmp` (`bin/vld` benchmark):**
   - Finding: `bin/vld` previously wrote 256MB to `/tmp/.veldra_bench_$$`, vulnerable to symlink/TOCTOU overwrite if executed as root.
   - Fix: Replaced with `mktemp /tmp/veldra-bench.XXXXXX` and `trap 'rm -f "$test_file"' RETURN`. Verified by `tests/operation_break_veldra.sh`.

### High
1. **Unrestricted root execution of `veldra-daemon.service`:**
   - Finding: `veldra-daemon` previously ran as unconfined root without systemd sandboxing.
   - Fix: Added `NoNewPrivileges=yes`, `PrivateTmp=yes`, `PrivateNetwork=yes`, `ProtectHome=yes`, `ProtectKernelLogs=yes`, `ProtectClock=yes`, `ProtectControlGroups=yes`, `ProtectHostname=yes`, `RestrictNamespaces=yes`, `RestrictRealtime=yes`, `RestrictSUIDSGID=yes`, `LockPersonality=yes`, `MemoryDenyWriteExecute=yes`, `SystemCallArchitectures=native`, `CapabilityBoundingSet=CAP_KILL CAP_SYS_NICE CAP_DAC_OVERRIDE`, `ReadOnlyPaths=/`, and explicit `ReadWritePaths=/run/veldra-daemon /var/log /sys/devices/system/cpu /sys/class/drm /proc`.
2. **Unverified remote ELF binary replacement in `veldra-update`:**
   - Finding: `veldra-update` previously copied precompiled `veldra-daemon` and `veldra-ctl` binaries from remote `git clone` as root without cryptographic signature verification.
   - Fix: Removed automatic remote ELF binary overwriting from `veldra-update`. Shell scripts synced from GitHub are now syntax-verified (`bash -n`) before atomic `install -m 755`, and `--no-repo-sync` is supported for pure signed-package updates.
3. **Blind `--overwrite="*"` in privileged package installs:**
   - Finding: `vld`, `veldra-install`, and `veldra-update` passed `--overwrite="*"` to `pacman`, which could silently clobber owned files.
   - Fix: Removed `--overwrite="*"` from all three tools.

### Medium
1. **World-readable user home directory in `veldra-install`:**
   - Finding: `veldra-install` set `chmod 755 "/home/$USER_NAME"`.
   - Fix: Tightened to `chmod 700 "/home/$USER_NAME"`.
2. **Path traversal in `veldra-snap` snapshot names:**
   - Finding: User-supplied snapshot names needed strict validation before touching `/.snapshots` or top-level Btrfs subvolumes.
   - Fix: Explicitly rejects names containing `/` or `..` (verified by regression test).
3. **Lack of Mandatory Access Control (SELinux / AppArmor):**
   - Status: Open / Documented. Veldra currently relies on UFW (`veldra-shield`), DNS-over-TLS, systemd service sandboxing, and kernel sysctl hardening (`tcp_syncookies=1`, `rp_filter=1`, `kptr_restrict=1`). AppArmor can be added optionally via kernel cmdline `lsm=landlock,lockdown,yama,integrity,apparmor,bpf` without breaking Steam/Proton, but is not yet enforced by default.

### Low
1. **Unsigned out-of-tree DKMS modules (`aic8800`):**
   - Status: DKMS modules built in chroot are unsigned (incompatible with UEFI Secure Boot unless MOK-signed). Documented in `KNOWN_ISSUES.md`.
2. **External tools not installed on audit host:**
   - `shellcheck`, `cargo-audit`, and `lynis` were not present on the host environment; static analysis used `cargo clippy -- -D warnings`, `bash -n`, `sh -n`, and targeted grep/permission audits.
