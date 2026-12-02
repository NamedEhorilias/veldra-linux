use std::env;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use veldra_daemon::{
    capture_hw_state, classify_pressure, detect_workload_from_names, enter_gaming_hw_state,
    find_amdgpu_devices, find_stateless_oom_candidate, has_manual_power_override,
    is_gamemoded_running, protect_desktop_daemons, read_cpu_governor, read_hwmon_sensors,
    read_system_meminfo, read_system_psi, recommend_build_jobs, restore_hw_state, scan_processes,
    scan_user_process_names, PressureTier, SavedHwState, WorkloadMode,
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

#[allow(clippy::too_many_arguments)]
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
        .unwrap_or(3000);

    let self_pid = std::process::id();
    let cpu_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);

    let mut last_mode = WorkloadMode::Desktop;
    let mut last_tier = PressureTier::Normal;
    let mut saved_hw: Option<SavedHwState> = None;
    let mut last_state_write_ts: u64 = 0;
    let mut last_protect_ts: u64 = 0;
    let mut last_thermal_ts: u64 = 0;

    log_event(
        &format!(
            "veldra-daemon v1.1.1 started (pid={}, threads={}, interval={}ms, dry_run={})",
            self_pid, cpu_threads, interval_ms, dry_run
        ),
        dry_run,
    );

    loop {
        let now_ts = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        let mem = read_system_meminfo();
        let psi = read_system_psi();
        let tier = classify_pressure(&mem, &psi);

        // Fast lightweight user-space process name scan (no /proc/<pid>/status reads when Normal)
        let user_procs = scan_user_process_names();
        let names: Vec<String> = user_procs.iter().map(|(_, n)| n.clone()).collect();
        let (mode, trigger) = detect_workload_from_names(&names);
        let amdgpu_count = find_amdgpu_devices().len();
        let rec_jobs = recommend_build_jobs(mem.total_kb, cpu_threads);

        // Periodically protect compositor & PipeWire via oom_score_adj (every 60s)
        if now_ts.saturating_sub(last_protect_ts) >= 60 {
            protect_desktop_daemons(&user_procs, dry_run);
            last_protect_ts = now_ts;
        }

        // 1. Dynamic Game Auto-Tuner with exact state save/restore & zero conflict
        if mode != last_mode {
            match mode {
                WorkloadMode::Gaming => {
                    let manual = has_manual_power_override();
                    let gm_active = is_gamemoded_running(&names);
                    // Yield CPU governor if user pinned a profile or gamemoded is managing CPU
                    let manage_cpu = !manual && !gm_active;
                    let state = capture_hw_state(manage_cpu);
                    let (cpus, gpus) = enter_gaming_hw_state(&state, dry_run);
                    log_event(
                        &format!(
                            "AUTOTUNE: Gaming detected ({:?}) -> GPU high ({} dev), CPU perf ({} cores, gamemoded={}, manual_override={})",
                            trigger, gpus, cpus, gm_active, manual
                        ),
                        dry_run,
                    );
                    saved_hw = Some(state);
                }
                WorkloadMode::Desktop | WorkloadMode::Compiling => {
                    if let Some(prev) = saved_hw.take() {
                        let (cpus, gpus) = restore_hw_state(&prev, dry_run);
                        log_event(
                            &format!(
                                "AUTOTUNE: Game exited -> restored exact previous HW state (CPU {:?}: {} cores, GPU: {} dev)",
                                prev.cpu_governor, cpus, gpus
                            ),
                            dry_run,
                        );
                    }
                }
            }
            last_mode = mode;
        }

        // 2. Data-Safe PSI Memory Guardian (NEVER calls drop_caches, NEVER kills user apps)
        if tier != last_tier && tier != PressureTier::Normal {
            log_event(
                &format!(
                    "MEMGUARD [{}]: avail={:.1}%, swap_free={:.1}%, psi_some={:.2}%, psi_full={:.2}%",
                    tier.as_str(),
                    mem.available_pct(),
                    mem.swap_free_pct(),
                    psi.some_avg10,
                    psi.full_avg10
                ),
                dry_run,
            );
        }

        if tier == PressureTier::Emergency {
            let full_procs = scan_processes();
            if let Some(worker) = find_stateless_oom_candidate(&full_procs, mem.total_kb, self_pid) {
                log_event(
                    &format!(
                        "MEMGUARD [EMERGENCY]: Terminating runaway stateless build worker '{}' (pid={}, rss={}MB) to protect desktop & unsaved apps",
                        worker.name,
                        worker.pid,
                        worker.rss_kb / 1024
                    ),
                    dry_run,
                );
                if !dry_run {
                    let _ = Command::new("kill")
                        .args(["-TERM", &worker.pid.to_string()])
                        .status();
                }
            }
        }

        // 3. Thermal Watchdog (poll sensors every 15s, not every cycle)
        if now_ts.saturating_sub(last_thermal_ts) >= 15 {
            for s in read_hwmon_sensors() {
                if s.temp_c >= 90.0 {
                    log_event(
                        &format!("THERMAL [WARNING]: {} ({}) at {:.1} C", s.chip, s.label, s.temp_c),
                        dry_run,
                    );
                }
            }
            last_thermal_ts = now_ts;
        }

        // Write tmpfs state JSON only on state change or every 15s (zero SSD wear)
        if once || tier != last_tier || now_ts.saturating_sub(last_state_write_ts) >= 15 {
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
            last_state_write_ts = now_ts;
        }
        last_tier = tier;

        if once {
            break;
        }
        thread::sleep(Duration::from_millis(interval_ms));
    }
}
