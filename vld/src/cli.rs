use clap::{Parser, Subcommand};

/// vld — Package manager for Veldra Linux
#[derive(Parser, Debug)]
#[command(
    name = "vld",
    version,
    about = "Veldra Linux package manager",
    long_about = None
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Search for packages
    Search {
        /// Package name or keyword
        query: String,
        /// Output as JSON
        #[arg(long)]
        json: bool,
    },

    /// Show package information
    Info {
        /// Package name or path to a .vldpkg file
        package: String,
        /// Root directory of the target installation
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Install a package
    Install {
        /// Package name(s) or path(s) to .vldpkg files
        #[arg(required = true)]
        packages: Vec<String>,
        /// Show what would be done without installing
        #[arg(long)]
        dry_run: bool,
        /// Install to an alternate root (for testing)
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Remove an installed package
    Remove {
        /// Package name(s) to remove
        #[arg(required = true)]
        packages: Vec<String>,
        /// Show what would be done without removing
        #[arg(long)]
        dry_run: bool,
        /// Install root (must match the root used during install)
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Update package database
    Update,

    /// Upgrade installed packages
    Upgrade {
        /// Show what would be done without upgrading
        #[arg(long)]
        dry_run: bool,
    },

    /// List installed packages
    List {
        /// Show only explicitly installed packages
        #[arg(long)]
        explicit: bool,
        /// Output as JSON
        #[arg(long)]
        json: bool,
        /// Root directory of the target installation
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// List files installed by a package
    Files {
        /// Package name
        package: String,
        /// Root directory of the target installation
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Show which package owns a file
    Owner {
        /// File path
        path: String,
        /// Root directory of the target installation
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Verify integrity of installed package(s)
    Verify {
        /// Package name (or omit to verify all)
        package: Option<String>,
        /// Verify all installed packages
        #[arg(long)]
        all: bool,
        /// Root directory
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Clean package cache
    Clean,

    /// Show transaction history
    History {
        /// Root directory of the target installation
        #[arg(long, default_value = "/")]
        root: String,
    },

    /// Show system diagnostics
    Doctor,

    /// Manage repositories
    Repo {
        #[command(subcommand)]
        subcmd: RepoSubcommand,
    },

    /// Build a package from a recipe
    Source {
        #[command(subcommand)]
        subcmd: SourceSubcommand,
    },
}

#[derive(Subcommand, Debug)]
pub enum RepoSubcommand {
    /// List configured repositories
    List,
    /// Enable a repository
    Enable {
        name: String,
    },
    /// Disable a repository
    Disable {
        name: String,
    },
}

#[derive(Subcommand, Debug)]
pub enum SourceSubcommand {
    /// Build a package from a recipe
    Build {
        /// Path to recipe.toml
        recipe: String,
    },
}
