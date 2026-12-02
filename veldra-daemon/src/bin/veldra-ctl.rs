use std::env;
use std::fs;
use std::thread;

use veldra_daemon::{
    classify_pressure, detect_workload_from_names, find_amdgpu_devices, read_cpu_governor,
    read_hwmon_sensors, read_system_meminfo, read_system_psi, recommend_build_jobs, scan_processes,
};

const STATE_FILE: &str = "/run/veldra-daemon/state.json";

fn main() {
    let cmd = env::args().nth(1).unwrap_or_else(|| "status".to_string());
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
    let cpu_threads = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4);
    let rec_jobs = recommend_build_jobs(mem.total_kb, cpu_threads);

    match cmd.as_str() {
        "jobs" => {
            println!("{}", rec_jobs);
        }
        "sensors" => {
            println!("=== Veldra Hardware Thermal Sensors ===");
            let sensors = read_hwmon_sensors();
            if sensors.is_empty() {
                println!("No hwmon temperature sensors detected.");
            } else {
                for s in sensors {
                    println!("{:<18} {:<16} {:>5.1} C", s.chip, s.label, s.temp_c);
                }
            }
        }
        "mem" => {
            println!("=== Veldra PSI Memory Guardian ===");
            println!(
                "RAM Available  : {:.1} MB / {:.1} MB ({:.1}%)",
                mem.available_kb as f64 / 1024.0,
                mem.total_kb as f64 / 1024.0,
                mem.available_pct()
            );
            println!(
                "Swap/ZRAM Free : {:.1} MB / {:.1} MB ({:.1}%)",
                mem.swap_free_kb as f64 / 1024.0,
                mem.swap_total_kb as f64 / 1024.0,
                mem.swap_free_pct()
            );
            println!("Dirty Pages    : {:.1} MB", mem.dirty_kb as f64 / 1024.0);
            println!(
                "PSI Stall      : some avg10={:.2}% | full avg10={:.2}%",
                psi.some_avg10, psi.full_avg10
            );
            println!("Guardian Tier  : {}", tier.as_str());
        }
        "json" => {
            if let Ok(state) = fs::read_to_string(STATE_FILE) {
                print!("{}", state);
            } else {
                println!(
                    "{{\"pressure_tier\":\"{}\",\"workload_mode\":\"{}\",\"mem_available_pct\":{:.1},\"psi_some_avg10\":{:.2},\"psi_full_avg10\":{:.2},\"recommended_build_jobs\":{}}}",
                    tier.as_str(),
                    mode.as_str(),
                    mem.available_pct(),
                    psi.some_avg10,
                    psi.full_avg10,
                    rec_jobs
                );
            }
        }
        _ => {
            let daemon_live = fs::metadata(STATE_FILE).is_ok();
            let amdgpu_devs = find_amdgpu_devices().len();
            let cpu_gov = read_cpu_governor();
            println!("=== Veldra Native Daemon Telemetry (v{}) ===", env!("CARGO_PKG_VERSION"));
            println!(
                "Daemon State   : {}",
                if daemon_live { "Active (/run/veldra-daemon/state.json)" } else { "Standby (live kernel probe)" }
            );
            println!(
                "Workload Mode  : {}{}",
                mode.as_str(),
                trigger
                    .as_ref()
                    .map(|t| format!(" (trigger: {})", t))
                    .unwrap_or_default()
            );
            println!(
                "Memory Guard   : {} (RAM free: {:.1}%, Swap free: {:.1}%, PSI full: {:.2}%)",
                tier.as_str(),
                mem.available_pct(),
                mem.swap_free_pct(),
                psi.full_avg10
            );
            println!("CPU Governor   : {} ({} threads, safe build jobs: {})", cpu_gov, cpu_threads, rec_jobs);
            println!("AMD GPU Count  : {} (RADV/DPM auto-tuner ready)", amdgpu_devs);
        }
    }
}
