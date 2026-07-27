use clap::{Parser, Subcommand};

/// vapp — Standalone graphical application launcher for Veldra Linux
///
/// Launch graphical applications from a text TTY without installing
/// a full desktop environment. vapp bootstraps a minimal Wayland
/// session (seat, audio, portals) and runs your app inside a
/// lightweight compositor.
#[derive(Parser, Debug)]
#[command(
    name = "vapp",
    version,
    about = "Launch graphical applications from TTY",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Launch a graphical application
    Run {
        /// Application name or binary path
        application: String,

        /// Force a specific backend by name (cage, gamescope, xorg).
        /// Use --cage / --gamescope / --x11 for shorthand.
        #[arg(long, conflicts_with_all = ["cage", "gamescope", "x11"])]
        backend: Option<String>,

        /// Force the Cage kiosk compositor backend
        #[arg(long, conflicts_with_all = ["backend", "gamescope", "x11"])]
        cage: bool,

        /// Force the Gamescope gaming compositor backend
        #[arg(long, conflicts_with_all = ["backend", "cage", "x11"])]
        gamescope: bool,

        /// Force the Xorg/xinit legacy fallback backend
        #[arg(long, conflicts_with_all = ["backend", "cage", "gamescope"])]
        x11: bool,

        /// Show the session plan without launching
        #[arg(long)]
        explain: bool,

        /// Run in fullscreen mode
        #[arg(long, conflicts_with = "windowed")]
        fullscreen: bool,

        /// Run in windowed mode (overrides fullscreen default for some backends)
        #[arg(long, conflicts_with = "fullscreen")]
        windowed: bool,

        /// Hint to the application to use its native Wayland backend.
        /// Sets ELECTRON_OZONE_PLATFORM_HINT=wayland and GDK_BACKEND=wayland.
        /// Does not change the compositor backend selection.
        #[arg(long)]
        wayland: bool,

        /// Extra arguments passed to the application
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        extra_args: Vec<String>,
    },

    /// Check system readiness for graphical sessions
    Doctor,

    /// List active vapp sessions
    Sessions,

    /// View logs for a session
    Logs {
        /// Session ID
        session_id: String,
    },

    /// Stop a running session
    Stop {
        /// Session ID
        session_id: String,
    },

    /// Manage compositor backends
    Backend {
        #[command(subcommand)]
        subcmd: BackendSubcommand,
    },

    /// View or manage vapp configuration
    Config {
        #[command(subcommand)]
        subcmd: ConfigSubcommand,
    },

    /// List known graphical applications
    List,

    /// Show information about an application
    Info {
        /// Application name
        application: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum BackendSubcommand {
    /// List available backends
    List,
    /// Show details about a backend
    Info {
        /// Backend name
        name: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum ConfigSubcommand {
    /// Show current configuration
    Show,
}
