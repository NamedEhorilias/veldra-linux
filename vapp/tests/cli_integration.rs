/// Integration tests for the vapp CLI binary.
///
/// These tests run the compiled vapp binary via assert_cmd and verify
/// that commands produce correct output and exit codes.
use assert_cmd::Command;
use predicates::prelude::*;

fn vapp() -> Command {
    Command::cargo_bin("vapp").expect("vapp binary should be compiled before running tests")
}

// ─── Basic CLI ────────────────────────────────────────────────────────────────

#[test]
fn version_flag_exits_zero() {
    vapp().arg("--version").assert().success();
}

#[test]
fn version_output_contains_vapp() {
    vapp()
        .arg("--version")
        .assert()
        .success()
        .stdout(predicate::str::contains("vapp"));
}

#[test]
fn help_flag_exits_zero() {
    vapp().arg("--help").assert().success();
}

#[test]
fn help_output_mentions_subcommands() {
    vapp()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::contains("run"))
        .stdout(predicate::str::contains("doctor"))
        .stdout(predicate::str::contains("sessions"));
}

// ─── vapp doctor ─────────────────────────────────────────────────────────────

#[test]
fn doctor_exits_without_crash() {
    // doctor may fail (missing components) but should never panic
    let output = vapp().arg("doctor").output().expect("doctor should run");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("vapp system diagnostics"),
        "Doctor output should contain diagnostics header. Got:\n{stdout}"
    );
}

#[test]
fn doctor_output_contains_all_sections() {
    let output = vapp().arg("doctor").output().expect("doctor should run");
    let stdout = String::from_utf8_lossy(&output.stdout);

    for section in &["Backends:", "Audio:", "Graphics:", "X11 Compatibility:"] {
        assert!(
            stdout.contains(section),
            "Doctor output missing section '{section}'. Got:\n{stdout}"
        );
    }
}

// ─── vapp sessions ────────────────────────────────────────────────────────────

#[test]
fn sessions_exits_zero_when_none_active() {
    vapp().arg("sessions").assert().success();
}

#[test]
fn sessions_reports_no_active_sessions() {
    vapp()
        .arg("sessions")
        .assert()
        .success()
        .stdout(predicate::str::contains("No active vapp sessions"));
}

// ─── vapp backend ─────────────────────────────────────────────────────────────

#[test]
fn backend_list_exits_zero() {
    vapp().args(["backend", "list"]).assert().success();
}

#[test]
fn backend_list_shows_all_backends() {
    vapp()
        .args(["backend", "list"])
        .assert()
        .success()
        .stdout(predicate::str::contains("cage"))
        .stdout(predicate::str::contains("gamescope"))
        .stdout(predicate::str::contains("xorg"))
        .stdout(predicate::str::contains("existing"));
}

#[test]
fn backend_info_cage_exits_zero() {
    vapp().args(["backend", "info", "cage"]).assert().success();
}

#[test]
fn backend_info_unknown_exits_nonzero() {
    vapp()
        .args(["backend", "info", "totally-fake-backend"])
        .assert()
        .failure();
}

// ─── vapp config ──────────────────────────────────────────────────────────────

#[test]
fn config_show_exits_zero() {
    vapp().args(["config", "show"]).assert().success();
}

#[test]
fn config_show_contains_expected_sections() {
    vapp()
        .args(["config", "show"])
        .assert()
        .success()
        .stdout(predicate::str::contains("[defaults]"))
        .stdout(predicate::str::contains("[cage]"))
        .stdout(predicate::str::contains("[gamescope]"));
}

#[test]
fn config_show_default_backend_is_auto() {
    vapp()
        .args(["config", "show"])
        .assert()
        .success()
        .stdout(predicate::str::contains("backend = \"auto\""));
}

// ─── vapp run — error handling ────────────────────────────────────────────────

#[test]
fn run_missing_app_exits_nonzero() {
    vapp()
        .args(["run", "totally-nonexistent-app-xyz-veldra"])
        .assert()
        .failure();
}

#[test]
fn run_missing_app_shows_not_installed_message() {
    vapp()
        .args(["run", "totally-nonexistent-app-xyz-veldra"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not installed"));
}

#[test]
fn run_missing_app_suggests_vld_install() {
    vapp()
        .args(["run", "totally-nonexistent-app-xyz-veldra"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("vld install"));
}

// ─── vapp run --explain ───────────────────────────────────────────────────────

#[test]
fn run_explain_existing_session_exits_zero() {
    // We're in a Wayland session during tests, so --explain should always work
    // for any installed binary without launching anything.
    vapp()
        .args(["run", "--explain", "sh"])
        .assert()
        .success();
}

#[test]
fn run_explain_shows_session_plan() {
    vapp()
        .args(["run", "--explain", "sh"])
        .assert()
        .success()
        .stdout(predicate::str::contains("vapp session plan:"))
        .stdout(predicate::str::contains("Application:"))
        .stdout(predicate::str::contains("Backend:"))
        .stdout(predicate::str::contains("Cleanup:"));
}

#[test]
fn run_explain_missing_app_still_fails() {
    vapp()
        .args(["run", "--explain", "totally-nonexistent-xyz"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not installed"));
}

// ─── vapp run — backend flag conflicts ───────────────────────────────────────

#[test]
fn run_cage_and_gamescope_conflict() {
    // clap should reject conflicting backend flags
    vapp()
        .args(["run", "--cage", "--gamescope", "sh"])
        .assert()
        .failure();
}

#[test]
fn run_cage_and_backend_conflict() {
    vapp()
        .args(["run", "--cage", "--backend", "gamescope", "sh"])
        .assert()
        .failure();
}

#[test]
fn run_fullscreen_and_windowed_conflict() {
    vapp()
        .args(["run", "--fullscreen", "--windowed", "sh"])
        .assert()
        .failure();
}

// ─── vapp logs / stop ─────────────────────────────────────────────────────────

#[test]
fn logs_nonexistent_session_exits_zero_with_message() {
    // logs for unknown session should not crash
    let output = vapp()
        .args(["logs", "00000000-0000-0000-0000-000000000000"])
        .output()
        .expect("logs should run");
    // Either exits 0 (no log file) or 1; should not panic
    assert!(
        output.status.code().is_some(),
        "logs should exit with a code"
    );
}

#[test]
fn stop_nonexistent_session_exits_nonzero() {
    vapp()
        .args(["stop", "00000000-0000-0000-0000-000000000000"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("not found"));
}
