# Veldra Linux — Security Model

> **Status**: [PLANNED] — This document describes the intended security architecture.
> Nothing described here has been implemented or tested yet.

## Overview

Veldra Linux takes a practical, honest approach to security. We do not promise
"military-grade" or "unbreakable" security. We aim for sensible defaults,
transparent policies, and defense in depth.

## Principles

1. **Minimize root-running code** — system tools drop privileges early.
2. **No open services by default** — fresh installs expose no network services.
3. **Signed packages and repositories** — every package and repo index is signed.
4. **Transparent permissions** — users see what access applications request.
5. **No false promises** — we document what we protect against and what we don't.

## Package Security

### Signed Repositories

- Repository metadata is signed with Ed25519 keys.
- `vld` verifies signatures before processing package lists.
- Unsigned or tampered repositories are rejected by default.

### Signed Packages

- Each `.vldpkg` contains a detached signature over its manifest + payload checksums.
- `vld install` verifies the signature against trusted repository keys.
- Users can import additional signing keys for community repositories.

### Downgrade Protection

- `vld` tracks the highest installed version of each package.
- Downgrades require explicit `--allow-downgrade` flag.
- Repository metadata includes epoch to prevent replay attacks.

### TLS

- All repository connections use HTTPS by default.
- Certificate pinning is available for official repositories.
- Mirror configuration supports TLS verification.

## Build Security

### Sandboxed Builds

- `vld-build` runs package builds inside isolated namespaces.
- Builds have no network access by default.
- Build environments are reproducible from recipe files.
- No arbitrary root code execution without explicit `--allow-root-build`.

### Reproducibility [PLANNED]

- Long-term goal: bit-for-bit reproducible builds.
- Currently: documented build environment and fixed toolchain versions.

## Runtime Security

### Application Isolation

| Layer | Mechanism | Status |
|---|---|---|
| Flatpak sandbox | bubblewrap + seccomp | Supported via Flatpak |
| AppArmor profiles | MAC policy enforcement | [PLANNED] |
| vapp session cleanup | Process tree termination | [PLANNED] |
| No root GUI apps | vapp refuses to run as root | [PLANNED] |

### vapp Session Security

- `vapp` never runs graphical applications as root.
- After a `vapp` session ends, all spawned processes are terminated.
- Wayland socket, D-Bus session, and PipeWire are scoped to the session.
- XDG_RUNTIME_DIR is per-user with 0700 permissions.
- No unnecessary device access is passed to applications.

### Firewall

- nftables is the firewall backend.
- Default policy: deny all incoming, allow all outgoing.
- `vsvc` manages the firewall service.
- A simple frontend for rule management is planned.

## System Integrity

### File Verification

```
vld verify firefox        # Check installed files against manifest
vld verify --all          # Check all packages
```

- Checksums (BLAKE3) stored in local database.
- Modified files are reported with diff summary.
- Missing files are clearly indicated.

### Transaction Journal

- Every `vld install`, `remove`, and `upgrade` is recorded.
- Journal includes timestamp, packages, user, and outcome.
- `vld history` shows recent transactions.
- `vld rollback` reverts to a previous state (requires Btrfs snapshots).

### os-release

```ini
# /etc/os-release
NAME="Veldra Linux"
ID=veldra
ID_LIKE=
VERSION_ID=0.1.0
PRETTY_NAME="Veldra Linux 0.1.0"
HOME_URL="https://veldra.org"
BUG_REPORT_URL="https://github.com/veldra/veldra/issues"
```

## What We Do NOT Promise

- We do not promise protection against all zero-day exploits.
- We do not promise Secure Boot support on first release.
- We do not promise resistance to physical access attacks.
- We do not promise SELinux integration on first release.
- We do not bypass application-level security (e.g., anti-cheat).
- We do not substitute OS-level identity for application credentials.
- We do not include security theater features.

## Security Reporting

Security issues should be reported via:
- Private GitHub security advisory (preferred)
- Email: security@veldra.org (when available)

Do not report security issues in public GitHub issues.

## Future Work

- [ ] Secure Boot support
- [ ] AppArmor default profiles for common applications
- [ ] Automated security advisory tracking
- [ ] SBOM generation for all packages
- [ ] License compliance checking in vld-build
- [ ] Kernel hardening profile (sysctl defaults)
- [ ] Stack canaries and ASLR verification in builds
