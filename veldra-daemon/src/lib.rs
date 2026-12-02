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

/// Critical system processes that memguard must NEVER terminate
pub const PROTECTED_PROCESSES: &[&str] = &[
    "systemd",
    "init",
    "dbus-daemon",
    "dbus-broker",
    "pipewire",
    "wireplumber",
    "kwin_wayland",
    "kwin_x11",
    "gnome-shell",
    "hyprland",
    "xfwm4",
    "Xorg",
    "Xwayland",
    "sddm",
    "gdm",
    "lightdm",
    "NetworkManager",
    "sshd",
    "veldra-daemon",
    "plasmashell",
    "bash",
    "zsh",
    "sudo",
    "polkitd",
];

/// Process name patterns indicating an active game session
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
    "hl2_linux",
    "retroarch",
    "vkcube",
];

/// Process name patterns indicating heavy compilation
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

/// Classify current memory pressure into a graduated action tier
pub fn classify_pressure(mem: &MemInfo, psi: &MemoryPsi) -> PressureTier {
    let avail_pct = mem.available_pct();
    let swap_free_pct = mem.swap_free_pct();

    // Emergency: critically low RAM AND swap nearly exhausted (or extreme full stall)
    if (avail_pct < 4.0 && (mem.swap_total_kb == 0 || swap_free_pct < 8.0))
        || psi.full_avg10 >= 35.0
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

/// Determine if a process name is protected from OOM intervention
pub fn is_protected_process(name: &str) -> bool {
    PROTECTED_PROCESSES
        .iter()
        .any(|p| p.eq_ignore_ascii_case(name))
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

/// Scan /proc for active process names and RSS memory
pub fn scan_processes() -> Vec<ProcessMem> {
    let mut list = Vec::new();
    let entries = match fs::read_dir("/proc") {
        Ok(e) => e,
        Err(_) => return list,
    };

    for entry in entries.flatten() {
        let fname = entry.file_name();
        let pid_str = fname.to_string_lossy();
        let pid: u32 = match pid_str.parse() {
            Ok(p) => p,
            Err(_) => continue,
        };
        if pid <= 2 {
            continue;
        }
        let comm_path = entry.path().join("comm");
        let name = match fs::read_to_string(&comm_path) {
            Ok(s) => s.trim().to_string(),
            Err(_) => continue,
        };
        let status_path = entry.path().join("status");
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

/// Find the highest-RAM non-protected process (candidate for emergency intervention)
pub fn find_top_reclaimable_process(procs: &[ProcessMem], self_pid: u32) -> Option<ProcessMem> {
    procs
        .iter()
        .filter(|p| p.pid != self_pid && p.rss_kb > 0 && !is_protected_process(&p.name))
        .max_by_key(|p| p.rss_kb)
        .cloned()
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

/// Locate AMD GPU DRM sysfs device directories (e.g., /sys/class/drm/card0/device)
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

/// Apply AMD GPU DPM performance mode (gaming = 3D_FULL_SCREEN, desktop = auto)
pub fn apply_amdgpu_mode(gaming: bool, dry_run: bool) -> usize {
    let devices = find_amdgpu_devices();
    let mut updated = 0usize;
    for dev in devices {
        let level_path = dev.join("power_dpm_force_performance_level");
        let profile_path = dev.join("pp_power_profile_mode");
        if !level_path.exists() {
            continue;
        }
        if dry_run {
            updated += 1;
            continue;
        }
        if gaming {
            if profile_path.exists() {
                if fs::write(&level_path, "manual\n").is_ok() {
                    // Profile 1 = 3D_FULL_SCREEN on Polaris (RX 470/480/570/580) and RDNA
                    let _ = fs::write(&profile_path, "1\n");
                    updated += 1;
                }
            } else if fs::write(&level_path, "high\n").is_ok() {
                updated += 1;
            }
        } else if fs::write(&level_path, "auto\n").is_ok() {
            updated += 1;
        }
    }
    updated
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

/// Read current CPU governor of cpu0
pub fn read_cpu_governor() -> String {
    fs::read_to_string("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor")
        .map(|s| s.trim().to_string())
        .unwrap_or_else(|_| "N/A".to_string())
}

/// Recommend safe parallel compiler jobs for the machine's RAM + CPU count
pub fn recommend_build_jobs(total_ram_kb: u64, cpu_threads: usize) -> usize {
    let ram_gb = total_ram_kb / (1024 * 1024);
    if ram_gb <= 4 {
        2.min(cpu_threads).max(1)
    } else if ram_gb <= 8 {
        // On 8GB RAM (e.g. Ryzen 5 1600 12T), cap at 6 jobs to avoid linker/rustc OOM thrashing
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
        assert!((psi.some_avg60 - 5.67).abs() < 0.001);
        assert!((psi.full_avg10 - 4.56).abs() < 0.001);
        assert!((psi.full_avg60 - 2.10).abs() < 0.001);
    }

    #[test]
    fn test_parse_meminfo_8gb_system() {
        let sample = "\
MemTotal:        8192000 kB
MemFree:          512000 kB
MemAvailable:    1638400 kB
Dirty:             16384 kB
SwapTotal:       8192000 kB
SwapFree:        6144000 kB
SReclaimable:     409600 kB
";
        let mem = parse_meminfo(sample);
        assert_eq!(mem.total_kb, 8_192_000);
        assert_eq!(mem.available_kb, 1_638_400);
        assert!((mem.available_pct() - 20.0).abs() < 0.01);
        assert!((mem.swap_free_pct() - 75.0).abs() < 0.01);
        assert_eq!(mem.dirty_kb, 16_384);
        assert_eq!(mem.reclaimable_kb, 409_600);
    }

    #[test]
    fn test_pressure_tiers_8gb_ram() {
        // Normal state
        let normal_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 3_000_000,
            swap_total_kb: 8_000_000,
            swap_free_kb: 7_500_000,
            ..Default::default()
        };
        let low_psi = MemoryPsi::default();
        assert_eq!(classify_pressure(&normal_mem, &low_psi), PressureTier::Normal);

        // Warning state: 10% RAM free
        let warn_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 800_000,
            swap_total_kb: 8_000_000,
            swap_free_kb: 5_000_000,
            ..Default::default()
        };
        assert_eq!(classify_pressure(&warn_mem, &low_psi), PressureTier::Warning);

        // High state: 6% RAM free + full stall 12%
        let high_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 480_000,
            swap_total_kb: 8_000_000,
            swap_free_kb: 2_000_000,
            ..Default::default()
        };
        let high_psi = MemoryPsi {
            some_avg10: 25.0,
            full_avg10: 12.0,
            ..Default::default()
        };
        assert_eq!(classify_pressure(&high_mem, &high_psi), PressureTier::High);

        // Emergency state: 3% RAM free + 4% swap free
        let emerg_mem = MemInfo {
            total_kb: 8_000_000,
            available_kb: 240_000,
            swap_total_kb: 8_000_000,
            swap_free_kb: 320_000,
            ..Default::default()
        };
        assert_eq!(classify_pressure(&emerg_mem, &high_psi), PressureTier::Emergency);
    }

    #[test]
    fn test_protected_processes_never_killed() {
        let procs = vec![
            ProcessMem { pid: 100, name: "kwin_wayland".into(), rss_kb: 1_500_000 },
            ProcessMem { pid: 200, name: "pipewire".into(), rss_kb: 500_000 },
            ProcessMem { pid: 300, name: "firefox-tab".into(), rss_kb: 900_000 },
            ProcessMem { pid: 400, name: "cc1plus".into(), rss_kb: 1_200_000 },
        ];
        let victim = find_top_reclaimable_process(&procs, 999).unwrap();
        assert_eq!(victim.pid, 400);
        assert_eq!(victim.name, "cc1plus");
    }

    #[test]
    fn test_workload_detection() {
        let gaming = vec!["systemd".into(), "bash".into(), "wine64-preloader".into()];
        assert_eq!(detect_workload_from_names(&gaming).0, WorkloadMode::Gaming);

        let compiling = vec!["systemd".into(), "rustc".into(), "bash".into()];
        assert_eq!(detect_workload_from_names(&compiling).0, WorkloadMode::Compiling);

        let desktop = vec!["systemd".into(), "oom_reaper".into(), "firefox".into(), "konsole".into()];
        assert_eq!(detect_workload_from_names(&desktop).0, WorkloadMode::Desktop);
    }

    #[test]
    fn test_recommend_build_jobs_ryzen_1600_8gb() {
        // Ryzen 5 1600 (12 threads) + 8 GB DDR4 -> 6 safe jobs
        assert_eq!(recommend_build_jobs(8 * 1024 * 1024, 12), 6);
        // High RAM 32 GB + 12 threads -> all 12 threads
        assert_eq!(recommend_build_jobs(32 * 1024 * 1024, 12), 12);
    }
}
