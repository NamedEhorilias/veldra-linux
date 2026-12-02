# Veldra Linux Performance Engineering Notes (PERFORMANCE.md)

Target Hardware: ASUS Prime B450M-K II, AMD Ryzen 5 1600 (6C/12T), AMD Radeon RX 470 4 GB (Polaris 10), 8 GB DDR4, SATA SSD, 1920x1080 @ 180 Hz.
Target Workloads: Minecraft, Roblox (Sober), GTA V, BeamNG.drive, The Sims 4, Steam/Wine/Proton, Rust/C++ programming, browser multitasking.

## Verified Active Optimizations (Kept)

1. **100% RAM zstd ZRAM (`etc/systemd/zram-generator.conf`):**
   - `zram-size = min(ram, 16384)`, `compression-algorithm = zstd`, `vm.swappiness = 180`, `vm.page-cluster = 0`.
   - Rationale: On 8 GB DDR4, zstd ZRAM compresses anonymous pages in RAM (~2-3x ratio), avoiding SATA SSD swap thrashing during browser + IDE + game workloads.
2. **Tight Dirty Page Writeback (`32 MB / 128 MB` in `etc/sysctl.d/99-veldra-performance.conf`):**
   - Rationale: Prevents multi-hundred-megabyte write queues on SATA SSD that cause desktop and game microstutters.
3. **Storage I/O Scheduler Rules (`etc/udev/rules.d/99-veldra-io.rules`):**
   - `mq-deadline` for SATA SSD (low tail latency), `none` for NVMe, `bfq` for HDD.
4. **High `vm.max_map_count = 2147483642` & TCP BBR + `fq`:**
   - Prevents memory-mapping crashes in Proton/Wine games (GTA V, BeamNG.drive, Sims 4) and improves network latency stability.
5. **RAM-Aware Compiler Guard (`etc/profile.d/99-veldra-dev.sh`):**
   - Caps `CARGO_BUILD_JOBS=6` and `MAKEFLAGS=-j6` on 8 GB RAM + 12-thread CPUs (Ryzen 5 1600) and prefers `mold`/`lld` linkers to prevent OOM stalls while compiling.
6. **Low-Overhead Native Daemon (`veldra-daemon`):**
   - Measured live footprint: **2440 KiB VmRSS (~2.38 MB)**, 3000 ms poll interval, zero `/proc/<pid>/status` scans during normal load, zero SSD writes during normal idle.
   - Coordinates cleanly with `gamemoded` and `veldra-power` (`manual_override`) and restores exact previous CPU governor and AMDGPU DPM state on game exit.
7. **MacShell Gaming Option (`--low-power`):**
   - On RX 470 4 GB + 8 GB RAM, MacShell's real-time Liquid Glass shader and live window capture (`ScreencopyView`) add GPU/VRAM overhead. `vld install macshell --low-power` disables live window capture and real-time refraction shader to preserve frametime and 1% Low FPS in games.

## Removed / Rejected Optimizations (Audit Cleanup)

1. **Removed `/proc/sys/vm/drop_caches` from `veldra-daemon`:** Forced cache eviction causes immediate re-reads from SATA SSD and worsens 1% Low frametime.
2. **Removed `amdgpu.ppfeaturemask=0xffffffff`:** Known risk of GPU hangs and 180 Hz display flicker on Polaris 10 (RX 470).
3. **Removed `si_support=1 cik_support=1`:** Irrelevant for GCN 4 Polaris 10 (only for GCN 1/2).
4. **Removed `RADV_PERFTEST=gpl`:** Obsolete; Graphics Pipeline Library is enabled by default since Mesa 23.1.
5. **No CPU/Kernel Security Mitigations Disabled:** Spectre/Meltdown and kernel protections remain intact.
