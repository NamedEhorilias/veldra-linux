use clap::Parser;
use env_logger::Env;
use std::process::ExitCode;

mod backends;
mod cli;
mod config;
mod doctor;
mod environment;
mod error;
mod session;

use cli::{Cli, Command};

fn main() -> ExitCode {
    env_logger::Builder::from_env(Env::default().default_filter_or("warn")).init();

    let cli = Cli::parse();

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vapp: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), error::VappError> {
    match cli.command {
        Command::Run {
            application,
            backend,
            cage,
            gamescope,
            x11,
            explain,
            fullscreen,
            windowed: _windowed,
            wayland,
            extra_args,
        } => {
            // Resolve shorthand backend flags into a backend name string.
            // --cage / --gamescope / --x11 are mutually exclusive with --backend
            // (enforced by clap conflicts_with_all).
            let backend_override: Option<&str> = if cage {
                Some("cage")
            } else if gamescope {
                Some("gamescope")
            } else if x11 {
                Some("xorg")
            } else {
                backend.as_deref()
            };

            if explain {
                cmd_run_explain(
                    &application,
                    backend_override,
                    fullscreen,
                    wayland,
                    &extra_args,
                )
            } else {
                cmd_run(
                    &application,
                    backend_override,
                    fullscreen,
                    wayland,
                    &extra_args,
                )
            }
        }
        Command::Doctor => cmd_doctor(),
        Command::Sessions => cmd_sessions(),
        Command::Logs { session_id } => cmd_logs(&session_id),
        Command::Stop { session_id } => cmd_stop(&session_id),
        Command::Backend { subcmd } => cmd_backend(subcmd),
        Command::Config { subcmd } => cmd_config(subcmd),
        Command::List => cmd_list(),
        Command::Info { application } => cmd_info(&application),
    }
}

fn cmd_run(
    app: &str,
    backend_override: Option<&str>,
    fullscreen: bool,
    force_wayland: bool,
    extra_args: &[String],
) -> Result<(), error::VappError> {
    // Refuse to run graphical applications as root
    if nix::unistd::geteuid().is_root() {
        return Err(error::VappError::RootForbidden);
    }

    let cfg = config::Config::load()?;
    let app_binary = environment::resolve_application(app)?;
    let mut env_info = environment::detect()?;

    // If --wayland was requested, propagate the hint into env_info so the session
    // can pass the right variables to the application.
    if force_wayland {
        env_info.force_wayland = true;
    }

    let selected = backends::select_backend(
        app,
        &app_binary,
        backend_override,
        &env_info,
        &cfg,
        fullscreen,
    )?;

    let sess = session::Session::new(app.to_string(), selected.clone(), cfg, env_info);

    println!(
        "vapp: launching {} via {} backend",
        app,
        selected.backend_name()
    );

    sess.launch(&app_binary, extra_args)?;

    println!("vapp: session ended");
    Ok(())
}

fn cmd_run_explain(
    app: &str,
    backend_override: Option<&str>,
    fullscreen: bool,
    force_wayland: bool,
    _extra_args: &[String],
) -> Result<(), error::VappError> {
    use colored::Colorize;

    let cfg = config::Config::load()?;
    let app_binary = environment::resolve_application(app)?;
    let mut env_info = environment::detect()?;

    if force_wayland {
        env_info.force_wayland = true;
    }

    let selected = backends::select_backend(
        app,
        &app_binary,
        backend_override,
        &env_info,
        &cfg,
        fullscreen,
    )?;

    println!("{}", "vapp session plan:".bold());
    println!("  {}     {}", "Application:".cyan(), app);
    println!("  {}          {}", "Binary:".cyan(), app_binary);
    println!(
        "  {}         {} ({})",
        "Backend:".cyan(),
        selected.backend_name(),
        selected.selection_reason()
    );
    println!(
        "  {}        {}",
        "XWayland:".cyan(),
        if selected.xwayland() {
            "available"
        } else {
            "not needed"
        }
    );
    println!(
        "  {}           {}",
        "Audio:".cyan(),
        if cfg.defaults.start_audio {
            "PipeWire will be started"
        } else {
            "disabled"
        }
    );
    println!(
        "  {}         {}",
        "Portals:".cyan(),
        if cfg.defaults.start_portals {
            "xdg-desktop-portal will be started"
        } else {
            "disabled"
        }
    );
    println!(
        "  {}    {}",
        "Seat manager:".cyan(),
        env_info.seat_manager_display()
    );
    println!(
        "  {}    {}",
        "Session type:".cyan(),
        if env_info.in_graphical_session {
            "existing graphical session"
        } else {
            "wayland (new session from TTY)"
        }
    );
    if force_wayland {
        println!(
            "  {}      ELECTRON_OZONE_PLATFORM_HINT=wayland, GDK_BACKEND=wayland",
            "Wayland hint:".cyan()
        );
    }
    println!(
        "  {}         All spawned processes killed on exit",
        "Cleanup:".cyan()
    );

    Ok(())
}

fn cmd_doctor() -> Result<(), error::VappError> {
    doctor::run_doctor()
}

fn cmd_sessions() -> Result<(), error::VappError> {
    let sessions = session::list_sessions()?;
    if sessions.is_empty() {
        println!("No active vapp sessions.");
    } else {
        println!(
            "{:<38} {:<20} {:<15} STARTED",
            "SESSION ID", "APPLICATION", "BACKEND"
        );
        for s in sessions {
            println!("{:<38} {:<20} {:<15} {}", s.id, s.application, s.backend, s.started);
        }
    }
    Ok(())
}

fn cmd_logs(session_id: &str) -> Result<(), error::VappError> {
    let log_path = session::session_log_path(session_id)?;
    if log_path.exists() {
        let content = std::fs::read_to_string(&log_path)?;
        print!("{content}");
    } else {
        eprintln!("No logs found for session {session_id}");
    }
    Ok(())
}

fn cmd_stop(session_id: &str) -> Result<(), error::VappError> {
    session::stop_session(session_id)?;
    println!("Session {session_id} stopped.");
    Ok(())
}

fn cmd_backend(subcmd: cli::BackendSubcommand) -> Result<(), error::VappError> {
    match subcmd {
        cli::BackendSubcommand::List => {
            let backends = backends::list_available();
            println!("{:<15} {:<12} DESCRIPTION", "BACKEND", "STATUS");
            for b in backends {
                println!("{:<15} {:<12} {}", b.name, b.status, b.description);
            }
        }
        cli::BackendSubcommand::Info { name } => {
            let info = backends::backend_info(&name)?;
            println!("{info}");
        }
    }
    Ok(())
}

fn cmd_config(subcmd: cli::ConfigSubcommand) -> Result<(), error::VappError> {
    match subcmd {
        cli::ConfigSubcommand::Show => {
            let cfg = config::Config::load()?;
            println!("{}", toml::to_string_pretty(&cfg).unwrap_or_default());
        }
    }
    Ok(())
}

fn cmd_list() -> Result<(), error::VappError> {
    // STUB: In a full system this queries vld for graphical application packages.
    println!("vapp: application listing requires the vld package manager.");
    println!("This feature is not yet implemented.");
    Ok(())
}

fn cmd_info(app: &str) -> Result<(), error::VappError> {
    // STUB: Would query package metadata from vld.
    println!(
        "vapp: application info for '{app}' requires the vld package manager."
    );
    println!("This feature is not yet implemented.");
    Ok(())
}
