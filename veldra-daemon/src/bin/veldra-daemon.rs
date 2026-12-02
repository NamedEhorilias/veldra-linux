use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use veldra_daemon::{
    apply_amdgpu_mode, apply_cpu_governor, classify_pressure, detect_workload_from_names,
    find_amdgpu_devices, find_top_reclaimable_process, read_cpu_governor, read_hwmon_sensors,
    read_system_meminfo, read_system_psi, recommend_build_jobs, scan_processes, PressureTier,
    WorkloadMode,
};

const STATE_DIR: &str = "/run/veldra-daemon";
const STATE_FILE: &str = "/run/veldra-daemon/state.json";
const LOG_FILE: &str = "/var/log/veldra-daemon.log";

fn log_event(msg: &str, dry_run: bool) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = format!("[{}] {}\n", ts, msg);
    if dry_run {
        eprint!("{}", line);
        return;
    }
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(LOG_FILE) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn write_state_json(
    tier: PressureTier,
    mode: WorkloadMode,
    trigger: &Option<String>,
    mem_avail_pct: f64,
    swap_free_pct: f64,
    psi_some: f64,
    psi_full: f64,
    amdgpu_count: usize,
    cpu_gov: &str,
    rec_jobs: usize,
    dry_run: bool,
) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let trigger_json = match trigger {
        Some(t) => format!("\"{}\"", t.replace('"', "")),
        None => "null".to_string(),
    };
    let json = format!(
        "{{\n  \"timestamp\": {},\n  \"pressure_tier\": \"{}\",\n  \"workload_mode\": \"{}\",\n  \"workload_trigger\": {},\n  \"mem_available_pct\": {:.1},\n  \"swap_free_pct\": {:.1},\n  \"psi_some_avg10\": {:.2},\n  \"psi_full_avg10\": {:.2},\n  \"amdgpu_devices\": {},\n  \"cpu_governor\": \"{}\",\n  \"recommended_build_jobs\": {}\n}}\n",
        ts,
        tier.as_str(),
        mode.as_str(),
        trigger_json,
        mem_avail_pct,
        swap_free_pct,
        psi_some,
        psi_full,
        amdgpu_count,
        cpu_gov,
        rec_jobs
    );

    if dry_run {
        println!("{}", json);
        return;
    }
    if fs::create_dir_all(STATE_DIR).is_ok() {
        let tmp = format!("{}.tmp", STATE_FILE);
        if fs::write(&tmp, &json).is_ok() {
            let _ = fs::rename(&tmp, STATE_FILE);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let once = args.iter().any(|a| a == "--once");
    let dry_run = args.iter().any(|a| a == "--dry-run");
    let interval_ms: u64 = args
        .windows(2)
        .find(|w| w[0] == "--interval")
        .and_then(|w| w[1].parse().ok())
        .unwrap_or(1500);

    let self_pid = std::process::id();
    let cpu_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let mut last_mode = WorkloadMode::Desktop;
    let mut last_trim_ts: u64 = 0;

    log_event(
        &format!(
            "veldra-daemon v1.1.0 started (pid={}, threads={}, interval={}ms, dry_run={})",
            self_pid, cpu_threads, interval_ms, dry_run
        ),
        dry_run,
    );

    loop {
        let mem = read_system_meminfo();
        let psi = read_system_psi();
        let tier = classify_pressure(&mem, &psi);
        let procs = scan_processes();
        let names: Vec<String> = procs
            .iter()
            .filter(|p| p.rss_kb > 0)
            .map(|p| p.name.clone())
            .collect();
        let (mode, trigger) = detect_workload_from_names(&names);
        let amdgpu_count = find_amdgpu_devices().len();
        let rec_jobs = recommend_build_jobs(mem.total_kb, cpu_threads);

        let now_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // 1. Dynamic Game / Workload Auto-Tuner
        if mode != last_mode {
            match mode {
                WorkloadMode::Gaming => {
                    let gpus = apply_amdgpu_mode(true, dry_run);
                    let cpus = apply_cpu_governor("performance", dry_run);
                    log_event(
                        &format!(
                            "AUTOTUNE: Gaming detected ({:?}) -> GPU 3D_FULL_SCREEN ({} dev), CPU performance ({} cores)",
                            trigger, gpus, cpus
                        ),
                        dry_run,
                    );
                }
                WorkloadMode::Desktop | WorkloadMode::Compiling => {
                    if last_mode == WorkloadMode::Gaming {
                        let gpus = apply_amdgpu_mode(false, dry_run);
                        let cpus = apply_cpu_governor("schedutil", dry_run);
                        if cpus == 0 {
                            let _ = apply_cpu_governor("powersave", dry_run);
                        }
                        log_event(
                            &format!(
                                "AUTOTUNE: Returned to {} -> GPU auto ({} dev), CPU balanced",
                                mode.as_str(),
                                gpus
                            ),
                            dry_run,
                        );
                    }
                }
            }
            last_mode = mode;
        }

        // 2. PSI-Driven Memory Guardian (protects 8GB RAM systems from OOM lockups)
        match tier {
            PressureTier::Normal => {}
            PressureTier::Warning => {
                // Proactive gentle pagecache trim if reclaimable memory > 256MB (at most once per 30s)
                if mem.reclaimable_kb > 262_144 && now_ts.saturating_sub(last_trim_ts) >= 30 {
                    log_event(
                        &format!(
                            "MEMGUARD [WARNING]: avail={:.1}%, psi_some={:.1}%, trimming pagecache",
                            mem.available_pct(),
                            psi.some_avg10
                        ),
                        dry_run,
                    );
                    if !dry_run {
                        let _ = fs::write("/proc/sys/vm/drop_caches", "1\n");
                    }
                    last_trim_ts = now_ts;
                }
            }
            PressureTier::High => {
                if now_ts.saturating_sub(last_trim_ts) >= 15 {
                    log_event(
                        &format!(
                            "MEMGUARD [HIGH]: avail={:.1}%, psi_full={:.1}%, reclaiming slabs & caches",
                            mem.available_pct(),
                            psi.full_avg10
                        ),
                        dry_run,
                    );
                    if !dry_run {
                        let _ = fs::write("/proc/sys/vm/drop_caches", "3\n");
                    }
                    last_trim_ts = now_ts;
                }
            }
            PressureTier::Emergency => {
                if let Some(victim) = find_top_reclaimable_process(&procs, self_pid) {
                    log_event(
                        &format!(
                            "MEMGUARD [EMERGENCY]: avail={:.1}%, swap_free={:.1}%, terminating runaway process '{}' (pid={}, rss={}MB) to prevent desktop freeze",
                            mem.available_pct(),
                            mem.swap_free_pct(),
                            victim.name,
                            victim.pid,
                            victim.rss_kb / 1024
                        ),
                        dry_run,
                    );
                    if !dry_run {
                        let _ = Command::new("kill")
                            .args(["-TERM", &victim.pid.to_string()])
                            .status();
                    }
                }
            }
        }

        // 3. Thermal Watchdog check (log warning if any sensor >= 90C)
        let sensors = read_hwmon_sensors();
        for s in &sensors {
            if s.temp_c >= 90.0 {
                log_event(
                    &format!("THERMAL [WARNING]: {} ({}) at {:.1} C", s.chip, s.label, s.temp_c),
                    dry_run,
                );
            }
        }

        let cpu_gov = read_cpu_governor();
        write_state_json(
            tier,
            mode,
            &trigger,
            mem.available_pct(),
            mem.swap_free_pct(),
            psi.some_avg10,
            psi.full_avg10,
            amdgpu_count,
            &cpu_gov,
            rec_jobs,
            dry_run,
        );

        if once {
            break;
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
}
