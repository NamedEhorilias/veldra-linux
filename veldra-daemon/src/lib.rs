use std::fs;
use std::path::{Path, PathBuf};

/// Parsed Linux Pressure Stall Information (/proc/pressure/memory)
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MemoryPsi {
    pub some_avg10: f64,
    pub some_avg60: f64,
    pub full_avg10: f64,
    pub full_avg60: f64,
}

impl Default for MemoryPsi {
    fn default() -> Self {
        Self {
            some_avg10: 0.0,
            some_avg60: 0.0,
            full_avg10: 0.0,
            full_avg60: 0.0,
        }
    }
}

/// Parsed memory metrics from /proc/meminfo (in KiB)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MemInfo {
    pub total_kb: u64,
    pub available_kb: u64,
    pub swap_total_kb: u64,
    pub swap_free_kb: u64,
    pub dirty_kb: u64,
    pub reclaimable_kb: u64,
}

impl MemInfo {
    pub fn available_pct(&self) -> f64 {
        if self.total_kb == 0 {
            return 100.0;
        }
        (self.available_kb as f64 / self.total_kb as f64) * 100.0
    }

    pub fn swap_free_pct(&self) -> f64 {
        if self.swap_total_kb == 0 {
            return 0.0;
        }
        (self.swap_free_kb as f64 / self.swap_total_kb as f64) * 100.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureTier {
    Normal,
    Warning,
    High,
    Emergency,
}

impl PressureTier {
    pub fn as_str(&self) -> &'static str {
        match self {
            PressureTier::Normal => "normal",
            PressureTier::Warning => "warning",
            PressureTier::High => "high",
            PressureTier::Emergency => "emergency",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkloadMode {
    Desktop,
    Gaming,
    Compiling,
}

impl WorkloadMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            WorkloadMode::Desktop => "desktop",
            WorkloadMode::Gaming => "gaming",
            WorkloadMode::Compiling => "compiling",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SensorReading {
    pub chip: String,
    pub label: String,
    pub temp_c: f64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessMem {
    pub pid: u32,
    pub name: String,
    pub rss_kb: u64,
}

/// Saved hardware state before entering gaming mode, restored verbatim on exit
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedHwState {
    pub cpu_governor: Option<String>,
    pub gpu_levels: Vec<(PathBuf, String)>,
}

/// Only stateless compiler/linker workers may be terminated in an extreme OOM emergency
/// so user editors, browsers, IDEs, and games with unsaved data are NEVER killed.
pub const STATELESS_BUILD_WORKERS: &[&str] = &[
    "cc1",
    "cc1plus",
    "rustc",
    "clang",
    "clang++",
    "ld",
    "ld.lld",
    "mold",
];

/// Critical desktop & audio daemons protected via oom_score_adj
pub const DESKTOP_PROTECTED: &[(&str, i32)] = &[
    ("kwin_wayland", -900),
    ("kwin_x11", -900),
    ("gnome-shell", -900),
    ("hyprland", -900),
    ("xfwm4", -900),
    ("Xorg", -900),
    ("Xwayland", -850),
    ("pipewire", -800),
    ("wireplumber", -800),
    ("sshd", -700),
];

/// Process names indicating an active game session (exact user-space matches)
pub const GAME_PATTERNS: &[&str] = &[
    "gamescope",
    "reaper",
    "wine64-preloader",
    "wine-preloader",
    "wineserver",
    "proton",
    "sober",
    "prismlauncher",
    "lutris",
    "heroic",
    "cs2",
    "dota2",
    "gta5.exe",
    "beamng.drive.x6",
    "retroarch",
];

/// Process names indicating active compilation
pub const COMPILER_PATTERNS: &[&str] = &[
    "rustc",
    "cc1",
    "cc1plus",
    "clang",
    "clang++",
    "ld.lld",
    "mold",
    "ninja",
];

/// Parse /proc/pressure/memory text into MemoryPsi
pub fn parse_psi(content: &str) -> MemoryPsi {
    let mut psi = MemoryPsi::default();
    for line in content.lines() {
        let is_some = line.starts_with("some ");
        let is_full = line.starts_with("full ");
        if !is_some && !is_full {
            continue;
        }
        for token in line.split_whitespace().skip(1) {
            if let Some(val_str) = token.strip_prefix("avg10=") {
                if let Ok(v) = val_str.parse::<f64>() {
                    if is_some {
                        psi.some_avg10 = v;
                    } else {
                        psi.full_avg10 = v;
                    }
                }
            } else if let Some(val_str) = token.strip_prefix("avg60=") {
                if let Ok(v) = val_str.parse::<f64>() {
                    if is_some {
                        psi.some_avg60 = v;
                    } else {
                        psi.full_avg60 = v;
                    }
                }
            }
        }
    }
    psi
}

/// Parse /proc/meminfo text into MemInfo
pub fn parse_meminfo(content: &str) -> MemInfo {
    let mut info = MemInfo::default();
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let key = match parts.next() {
            Some(k) => k,
            None => continue,
        };
        let val = match parts.next().and_then(|v| v.parse::<u64>().ok()) {
            Some(v) => v,
            None => continue,
        };
        match key {
            "MemTotal:" => info.total_kb = val,
            "MemAvailable:" => info.available_kb = val,
            "SwapTotal:" => info.swap_total_kb = val,
            "SwapFree:" => info.swap_free_kb = val,
            "Dirty:" => info.dirty_kb = val,
            "SReclaimable:" => info.reclaimable_kb = val,
            _ => {}
        }
    }
    info
}

/// Classify current memory pressure into a graduated tier
pub fn classify_pressure(mem: &MemInfo, psi: &MemoryPsi) -> PressureTier {
    let avail_pct = mem.available_pct();
    let swap_free_pct = mem.swap_free_pct();

    // Emergency: critically low RAM AND swap nearly exhausted AND severe full stall
    if (avail_pct < 3.0 && (mem.swap_total_kb == 0 || swap_free_pct < 5.0) && psi.full_avg10 >= 25.0)
        || psi.full_avg10 >= 40.0
    {
        return PressureTier::Emergency;
    }

    // High: low RAM combined with active full memory stalls
    if (avail_pct < 8.0 && psi.full_avg10 >= 10.0) || psi.full_avg10 >= 20.0 {
        return PressureTier::High;
    }

    // Warning: RAM getting tight or noticeable partial stalls
    if avail_pct < 12.0 || psi.some_avg10 >= 15.0 {
        return PressureTier::Warning;
    }

    PressureTier::Normal
}

/// Returns true ONLY for stateless compiler/linker workers that lose zero user data if restarted
pub fn is_stateless_build_worker(name: &str) -> bool {
    STATELESS_BUILD_WORKERS
        .iter()
        .any(|p| p.eq_ignore_ascii_case(name))
}

/// Find the largest stateless compiler worker exceeding 25% of total RAM.
/// Interactive apps (browsers, editors, IDEs, games) are NEVER selected.
pub fn find_stateless_oom_candidate(
    procs: &[ProcessMem],
    total_ram_kb: u64,
    self_pid: u32,
) -> Option<ProcessMem> {
    let min_rss_kb = total_ram_kb / 4;
    procs
        .iter()
        .filter(|p| {
            p.pid != self_pid
                && p.rss_kb >= min_rss_kb
                && is_stateless_build_worker(&p.name)
        })
        .max_by_key(|p| p.rss_kb)
        .cloned()
}

/// Classify workload mode from a slice of active user-space process names
pub fn detect_workload_from_names(names: &[String]) -> (WorkloadMode, Option<String>) {
    for name in names {
        let lower = name.to_ascii_lowercase();
        if lower == "oom_reaper" {
            continue;
        }
        if lower.starts_with("steam_app_") {
            return (WorkloadMode::Gaming, Some(name.clone()));
        }
        for pat in GAME_PATTERNS {
            if lower == *pat {
                return (WorkloadMode::Gaming, Some(name.clone()));
            }
        }
    }
    for name in names {
        let lower = name.to_ascii_lowercase();
        for pat in COMPILER_PATTERNS {
            if lower == *pat {
                return (WorkloadMode::Compiling, Some(name.clone()));
            }
        }
    }
    (WorkloadMode::Desktop, None)
}

/// Check if gamemoded is currently running in process list
pub fn is_gamemoded_running(names: &[String]) -> bool {
    names.iter().any(|n| n == "gamemoded")
}

/// Check if user manually pinned a power profile via veldra-power
pub fn has_manual_power_override() -> bool {
    Path::new("/run/veldra-daemon/manual_override").exists()
}

/// Read current PSI from /proc/pressure/memory
pub fn read_system_psi() -> MemoryPsi {
    match fs::read_to_string("/proc/pressure/memory") {
        Ok(content) => parse_psi(&content),
        Err(_) => MemoryPsi::default(),
    }
}

/// Read current MemInfo from /proc/meminfo
pub fn read_system_meminfo() -> MemInfo {
    match fs::read_to_string("/proc/meminfo") {
        Ok(content) => parse_meminfo(&content),
        Err(_) => MemInfo::default(),
    }
}

/// Lightweight scan of user-space process names only (skips /proc/<pid>/status during normal load)
pub fn scan_user_process_names() -> Vec<(u32, String)> {
    let mut list = Vec::new();
    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return list,
    };
    for entry in entries.flatten() {
        let fname = entry.file_name();
        let pid: u32 = match fname.to_string_lossy().parse() {
            Ok(p) if p > 2 => p,
            _ => continue,
        };
        let path = entry.path();
        // Kernel threads have no /proc/<pid>/exe target; reading link skips them cheaply
        if fs::read_link(path.join("exe")).is_err() {
            continue;
        }
        if let Ok(comm) = fs::read_to_string(path.join("comm")) {
            list.push((pid, comm.trim().to_string()));
        }
    }
    list
}

/// Full process scan including VmRSS (only invoked when memory pressure is elevated or by veldra-ctl)
pub fn scan_processes() -> Vec<ProcessMem> {
    let mut list = Vec::new();
    for (pid, name) in scan_user_process_names() {
        let status_path = format!("/proc/{}/status", pid);
        let mut rss_kb = 0u64;
        if let Ok(status) = fs::read_to_string(&status_path) {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("VmRSS:") {
                    rss_kb = rest
                        .split_whitespace()
                        .next()
                        .and_then(|v| v.parse::<u64>().ok())
                        .unwrap_or(0);
                    break;
                }
            }
        }
        list.push(ProcessMem { pid, name, rss_kb });
    }
    list
}

/// Apply protective oom_score_adj to desktop compositors and audio daemons
pub fn protect_desktop_daemons(procs: &[(u32, String)], dry_run: bool) {
    if dry_run {
        return;
    }
    for (pid, name) in procs {
        for (target_name, score) in DESKTOP_PROTECTED {
            if name.eq_ignore_ascii_case(target_name) {
                let adj_path = format!("/proc/{}/oom_score_adj", pid);
                let _ = fs::write(&adj_path, format!("{}\n", score));
            }
        }
    }
}

/// Read temperature sensors from /sys/class/hwmon
pub fn read_hwmon_sensors() -> Vec<SensorReading> {
    let mut readings = Vec::new();
    let hwmon_dir = Path::new("/sys/class/hwmon");
    let entries = match fs::read_dir(hwmon_dir) {
        Ok(e) => e,
        Err(_) => return readings,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let chip = fs::read_to_string(path.join("name"))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| "unknown".to_string());

        for idx in 1..=6 {
            let input_path = path.join(format!("temp{}_input", idx));
            if !input_path.exists() {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&input_path) {
                if let Ok(milli_c) = raw.trim().parse::<f64>() {
                    let temp_c = milli_c / 1000.0;
                    if temp_c > 0.0 && temp_c < 150.0 {
                        let label_path = path.join(format!("temp{}_label", idx));
                        let label = fs::read_to_string(&label_path)
                            .map(|s| s.trim().to_string())
                            .unwrap_or_else(|_| format!("temp{}", idx));
                        readings.push(SensorReading {
                            chip: chip.clone(),
                            label,
                            temp_c,
                        });
                    }
                }
            }
        }
    }
    readings
}

/// Locate AMD GPU DRM sysfs device directories (vendor 0x1002)
pub fn find_amdgpu_devices() -> Vec<PathBuf> {
    let mut devices = Vec::new();
    let drm_dir = Path::new("/sys/class/drm");
    let entries = match fs::read_dir(drm_dir) {
        Ok(e) => e,
        Err(_) => return devices,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if !s.starts_with("card") || s.contains('-') {
            continue;
        }
        let dev_path = entry.path().join("device");
        let vendor_path = dev_path.join("vendor");
        if let Ok(vendor) = fs::read_to_string(&vendor_path) {
            if vendor.trim().eq_ignore_ascii_case("0x1002") {
                devices.push(dev_path);
            }
        }
    }
    devices
}

/// Read current CPU governor of cpu0
pub fn read_cpu_governor() -> String {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "N/A".to_string())
}

/// Apply CPU governor across all cores
pub fn apply_cpu_governor(target: &str, dry_run: bool) -> usize {
    let cpu_dir = Path::new("/sys/devices/system/cpu");
    let entries = match fs::read_dir(cpu_dir) {
        Ok(e) => e,
        Err(_) => return 0,
    };
    let mut updated = 0usize;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let s = name.to_string_lossy();
        if !s.starts_with("cpu") || !s[3..].chars().all(|c| c.is_ascii_digit()) {
            continue;
        }
        let gov_path = entry.path().join("cpufreq/scaling_governor");
        if !gov_path.exists() {
            continue;
        }
        if dry_run {
            updated += 1;
            continue;
        }
        if fs::write(&gov_path, format!("{}\n", target)).is_ok() {
            updated += 1;
        }
    }
    updated
}

/// Capture current CPU governor and AMD GPU DPM levels before entering gaming mode
pub fn capture_hw_state(manage_cpu: bool) -> SavedHwState {
    let cpu_governor = if manage_cpu {
        let g = read_cpu_governor();
        if g != "N/A" { Some(g) } else { None }
    } else {
        None
    };

    let mut gpu_levels = Vec::new();
    for dev in find_amdgpu_devices() {
        let level_path = dev.join("power_dpm_force_performance_level");
        if let Ok(val) = fs::read_to_string(&level_path) {
            gpu_levels.push((level_path, val.trim().to_string()));
        }
    }

    SavedHwState {
        cpu_governor,
        gpu_levels,
    }
}

/// Enter gaming mode safely (uses standard 'high' DPM on RX 470 without unsafe ppfeaturemask)
pub fn enter_gaming_hw_state(saved: &SavedHwState, dry_run: bool) -> (usize, usize) {
    let cpus = if saved.cpu_governor.is_some() {
        apply_cpu_governor("performance", dry_run)
    } else {
        0
    };
    let mut gpus = 0usize;
    for (level_path, _) in &saved.gpu_levels {
        if dry_run {
            gpus += 1;
        } else if fs::write(level_path, "high\n").is_ok() {
            gpus += 1;
        }
    }
    (cpus, gpus)
}

/// Restore the EXACT hardware settings saved prior to entering gaming mode
pub fn restore_hw_state(saved: &SavedHwState, dry_run: bool) -> (usize, usize) {
    let cpus = if let Some(ref prev_gov) = saved.cpu_governor {
        apply_cpu_governor(prev_gov, dry_run)
    } else {
        0
    };
    let mut gpus = 0usize;
    for (level_path, prev_level) in &saved.gpu_levels {
        if dry_run {
            gpus += 1;
        } else if fs::write(level_path, format!("{}\n", prev_level)).is_ok() {
            gpus += 1;
        }
    }
    (cpus, gpus)
}

/// Recommend safe parallel compiler jobs for the machine's RAM + CPU count
pub fn recommend_build_jobs(total_ram_kb: u64, cpu_threads: usize) -> usize {
    let ram_gb = total_ram_kb / (1024 * 1024);
    if ram_gb <= 4 {
        2.min(cpu_threads).max(1)
    } else if ram_gb <= 8 {
        // On 8GB RAM (e.g. Ryzen 5 1600 12T), cap at 6 jobs to prevent compiler OOM thrashing
        6.min(cpu_threads).max(1)
    } else if ram_gb <= 12 {
        8.min(cpu_threads).max(1)
    } else {
        cpu_threads.max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_psi_valid() {
        let sample = "\
some avg10=12.34 avg60=5.67 avg300=1.23 total=99999
full avg10=4.56 avg60=2.10 avg300=0.50 total=12345
";
        let psi = parse_psi(sample);
        assert!((psi.some_avg10 - 12.34).abs() < 0.001);
        assert!((psi.full_avg10 - 4.56).abs() < 0.001);
    }

    #[test]
    fn test_parse_meminfo_8gb_system() {
        let sample = "\
MemTotal:        8192000 kB
MemAvailable:    1638400 kB
SwapTotal:       8192000 kB
SwapFree:        6144000 kB
Dirty:             16384 kB
SReclaimable:     409600 kB
";
        let mem = parse_meminfo(sample);
        assert_eq!(mem.total_kb, 8_192_000);
        assert!((mem.available_pct() - 20.0).abs() < 0.01);
        assert!((mem.swap_free_pct() - 75.0).abs() < 0.01);
    }

    #[test]
    fn test_pressure_tiers_8gb_ram() {
        let normal_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 3_000_000,
            swap_total_kb: 8_000_000,
            swap_free_kb: 7_500_000,
            ..Default::default()
        };
        assert_eq!(classify_pressure(&normal_mem, &MemoryPsi::default()), PressureTier::Normal);

        let emerg_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 160_000, // 2%
            swap_total_kb: 8_000_000,
            swap_free_kb: 200_000, // 2.5%
            ..Default::default()
        };
        let emerg_psi = MemoryPsi { some_avg10: 50.0, full_avg10: 30.0, ..Default::default() };
        assert_eq!(classify_pressure(&emerg_mem, &emerg_psi), PressureTier::Emergency);
    }

    #[test]
    fn test_user_apps_with_unsaved_data_never_selected_for_oom() {
        // Even if firefox, code, or a game uses 4GB of 8GB RAM, NEVER kill them!
        let procs = vec![
            ProcessMem { pid: 100, name: "firefox".into(), rss_kb: 4_000_000 },
            ProcessMem { pid: 200, name: "code".into(), rss_kb: 3_500_000 },
            ProcessMem { pid: 300, name: "kwin_wayland".into(), rss_kb: 1_500_000 },
            ProcessMem { pid: 400, name: "gta5.exe".into(), rss_kb: 3_800_000 },
        ];
        assert!(find_stateless_oom_candidate(&procs, 8_000_000, 999).is_none());
    }

    #[test]
    fn test_stateless_compiler_worker_selected_only_when_huge() {
        let procs = vec![
            ProcessMem { pid: 100, name: "firefox".into(), rss_kb: 3_000_000 },
            ProcessMem { pid: 200, name: "cc1plus".into(), rss_kb: 2_500_000 },
        ];
        let victim = find_stateless_oom_candidate(&procs, 8_000_000, 999).unwrap();
        assert_eq!(victim.pid, 200);
        assert_eq!(victim.name, "cc1plus");
    }

    #[test]
    fn test_workload_detection_ignores_oom_reaper() {
        let desktop = vec!["systemd".into(), "oom_reaper".into(), "firefox".into()];
        assert_eq!(detect_workload_from_names(&desktop).0, WorkloadMode::Desktop);

        let gaming = vec!["systemd".into(), "sober".into()];
        assert_eq!(detect_workload_from_names(&gaming).0, WorkloadMode::Gaming);
    }

    #[test]
    fn test_gamemoded_detection_prevents_conflict() {
        let with_gm = vec!["systemd".into(), "gamemoded".into(), "cs2".into()];
        assert!(is_gamemoded_running(&with_gm));
        let without_gm = vec!["systemd".into(), "cs2".into()];
        assert!(!is_gamemoded_running(&without_gm));
    }

    #[test]
    fn test_recommend_build_jobs_ryzen_1600_8gb() {
        assert_eq!(recommend_build_jobs(8 * 1024 * 1024, 12), 6);
        assert_eq!(recommend_build_jobs(16 * 1024 * 1024, 12), 12);
    }
}
