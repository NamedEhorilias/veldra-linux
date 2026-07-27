use colored::Colorize;

use crate::error::VappError;

/// System readiness diagnostic check.
pub fn run_doctor() -> Result<(), VappError> {
    println!("{}", "vapp system diagnostics".bold());
    println!("{}", "=".repeat(50));
    println!();

    let mut all_ok = true;

    // 1. Check we're not root
    check_item(
        "Running as non-root user",
        !nix::unistd::geteuid().is_root(),
        "vapp must not run as root",
        &mut all_ok,
    );

    // 2. Check seat manager
    let seatd = std::path::Path::new("/run/seatd.sock").exists();
    let elogind = std::path::Path::new("/run/elogind").exists()
        || std::path::Path::new("/run/systemd/seats").exists();
    check_item(
        "Seat manager (seatd or elogind)",
        seatd || elogind,
        if seatd {
            "seatd detected at /run/seatd.sock"
        } else if elogind {
            "elogind detected"
        } else {
            "Install and start seatd: vsvc enable seatd && vsvc start seatd"
        },
        &mut all_ok,
    );

    // 3. Check XDG_RUNTIME_DIR
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok();
    check_item(
        "XDG_RUNTIME_DIR",
        runtime_dir.is_some(),
        &runtime_dir.unwrap_or_else(|| "not set — ensure pam_rundir or elogind is configured".into()),
        &mut all_ok,
    );

    // 4. Check D-Bus
    check_binary("D-Bus session launcher", "dbus-run-session", &mut all_ok);

    // 5. Check Wayland compositors
    println!();
    println!("{}", "Backends:".bold());
    check_binary("  Cage compositor", "cage", &mut all_ok);
    let gamescope_ok = check_binary_optional("  Gamescope compositor", "gamescope");
    let xorg_ok = check_binary_optional("  Xorg/xinit fallback", "xinit");

    if !which::which("cage").is_ok() && !gamescope_ok && !xorg_ok {
        all_ok = false;
    }

    // 6. Check audio
    println!();
    println!("{}", "Audio:".bold());
    check_binary_optional("  PipeWire", "pipewire");
    check_binary_optional("  WirePlumber", "wireplumber");
    check_binary_optional("  PipeWire-Pulse", "pipewire-pulse");

    // 7. Check portals
    println!();
    println!("{}", "Desktop Portals:".bold());
    check_path_optional(
        "  xdg-desktop-portal",
        &[
            "/usr/libexec/xdg-desktop-portal",
            "/usr/lib/xdg-desktop-portal",
        ],
    );
    check_path_optional(
        "  portal-gtk backend",
        &[
            "/usr/libexec/xdg-desktop-portal-gtk",
            "/usr/lib/xdg-desktop-portal-gtk",
        ],
    );
    check_path_optional(
        "  portal-wlr backend",
        &[
            "/usr/libexec/xdg-desktop-portal-wlr",
            "/usr/lib/xdg-desktop-portal-wlr",
        ],
    );

    // 8. Check GPU
    println!();
    println!("{}", "Graphics:".bold());
    check_path_exists("  /dev/dri (GPU device nodes)", "/dev/dri", &mut all_ok);
    check_binary_optional("  Mesa (glxinfo)", "glxinfo");
    check_binary_optional("  Vulkan (vulkaninfo)", "vulkaninfo");

    // 9. Check XWayland
    println!();
    println!("{}", "X11 Compatibility:".bold());
    check_binary_optional("  XWayland", "Xwayland");

    // Summary
    println!();
    println!("{}", "=".repeat(50));
    if all_ok {
        println!(
            "{}",
            "✓ System is ready for vapp graphical sessions.".green().bold()
        );
    } else {
        println!(
            "{}",
            "✗ Some required components are missing.".red().bold()
        );
        println!("  Install veldra-graphical-runtime:");
        println!("    vld install veldra-graphical-runtime");
    }

    Ok(())
}

fn check_item(name: &str, ok: bool, detail: &str, all_ok: &mut bool) {
    if ok {
        println!("  {} {}: {}", "✓".green(), name, detail.dimmed());
    } else {
        println!("  {} {}: {}", "✗".red(), name, detail.yellow());
        *all_ok = false;
    }
}

fn check_binary(name: &str, binary: &str, all_ok: &mut bool) {
    let found = which::which(binary).is_ok();
    if found {
        let path = which::which(binary).unwrap();
        println!(
            "  {} {}: {}",
            "✓".green(),
            name,
            path.display().to_string().dimmed()
        );
    } else {
        println!(
            "  {} {}: {}",
            "✗".red(),
            name,
            format!("{binary} not found in PATH").yellow()
        );
        *all_ok = false;
    }
}

fn check_binary_optional(name: &str, binary: &str) -> bool {
    let found = which::which(binary).is_ok();
    if found {
        let path = which::which(binary).unwrap();
        println!(
            "  {} {}: {}",
            "✓".green(),
            name,
            path.display().to_string().dimmed()
        );
    } else {
        println!(
            "  {} {}: {}",
            "○".yellow(),
            name,
            format!("{binary} not found (optional)").dimmed()
        );
    }
    found
}

fn check_path_exists(name: &str, path: &str, all_ok: &mut bool) {
    let exists = std::path::Path::new(path).exists();
    if exists {
        println!("  {} {}", "✓".green(), name);
    } else {
        println!(
            "  {} {}: {}",
            "✗".red(),
            name,
            format!("{path} not found").yellow()
        );
        *all_ok = false;
    }
}

fn check_path_optional(name: &str, paths: &[&str]) {
    let found = paths.iter().any(|p| std::path::Path::new(p).exists());
    if found {
        println!("  {} {}", "✓".green(), name);
    } else {
        println!("  {} {}: {}", "○".yellow(), name, "not found (optional)".dimmed());
    }
}
