use clap::Parser;
use env_logger::Env;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

mod cli;
mod db;
mod error;
mod install;
mod package;
mod verify;

use cli::{Cli, Command};

fn main() -> ExitCode {
    env_logger::Builder::from_env(Env::default().default_filter_or("warn")).init();

    let cli = Cli::parse();

    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("vld: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cli: Cli) -> Result<(), error::VldError> {
    match cli.command {
        Command::Search { query, json } => cmd_search(&query, json),
        Command::Info { package, root } => cmd_info(&package, &PathBuf::from(root)),
        Command::Install { packages, dry_run, root } => {
            cmd_install(&packages, dry_run, &PathBuf::from(root))
        }
        Command::Remove { packages, dry_run, root } => {
            cmd_remove(&packages, dry_run, &PathBuf::from(root))
        }
        Command::Update => cmd_update(),
        Command::Upgrade { dry_run } => cmd_upgrade(dry_run),
        Command::List { explicit: _, json, root } => cmd_list(json, &PathBuf::from(root)),
        Command::Files { package, root } => cmd_files(&package, &PathBuf::from(root)),
        Command::Owner { path, root } => cmd_owner(&path, &PathBuf::from(root)),
        Command::Verify { package, all, root } => {
            cmd_verify(package.as_deref(), all, &PathBuf::from(root))
        }
        Command::Clean => cmd_clean(),
        Command::History { root } => cmd_history(&PathBuf::from(root)),
        Command::Doctor => cmd_doctor(),
        Command::Repo { subcmd } => cmd_repo(subcmd),
        Command::Source { subcmd } => cmd_source(subcmd),
    }
}

// ─── search ──────────────────────────────────────────────────────────────────

fn cmd_search(query: &str, _json: bool) -> Result<(), error::VldError> {
    // STUB: In a full system this queries the native repo, Flatpak, AppImage, Nix catalog.
    println!("vld: search is not yet implemented (requires repository infrastructure).");
    println!("     Searching for: {query}");
    println!();
    println!("Planned sources: native | flatpak | appimage | nix | community");
    Ok(())
}

// ─── info ─────────────────────────────────────────────────────────────────────

fn cmd_info(package: &str, root: &Path) -> Result<(), error::VldError> {
    use colored::Colorize;

    // If it's a path to a .vldpkg file, show info about the file
    if package.ends_with(".vldpkg") {
        let path = std::path::Path::new(package);
        if path.exists() {
            let parsed = package::parse_package(path)?;
            let m = &parsed.manifest.package;
            println!("{}: {}", "Name".cyan(), m.name);
            println!("{}: {}", "Version".cyan(), m.version);
            println!("{}: {}", "Description".cyan(), m.description);
            println!("{}: {}", "License".cyan(), m.license);
            println!("{}: {}", "Architecture".cyan(), m.architecture);
            println!("{}: {}", "Maintainer".cyan(), m.maintainer);
            println!("{}: {} files", "Files".cyan(), parsed.files.len());
            if let Some(app) = &parsed.application {
                println!("{}: {} (preferred: {})", "Graphical".cyan(), app.graphical, app.preferred_backend);
            }
            return Ok(());
        }
    }

    // Otherwise, query the local database
    let db = db::Database::open(root)?;
    match db.get_package(package) {
        Ok(pkg) => {
            println!("{}: {}", "Name".cyan(), pkg.name);
            println!("{}: {}", "Version".cyan(), pkg.version);
            println!("{}: {}", "Description".cyan(), pkg.description);
            println!("{}: {}", "License".cyan(), pkg.license);
            println!("{}: {}", "Architecture".cyan(), pkg.architecture);
            println!("{}: {}", "Maintainer".cyan(), pkg.maintainer);
            println!("{}: {}", "Installed".cyan(), pkg.install_date);
            println!("{}: {} bytes", "Size".cyan(), pkg.install_size);
            println!("{}: {}", "Source".cyan(), pkg.source);
        }
        Err(_) => {
            eprintln!(
                "vld: package \"{package}\" is not installed.\n\nSearch with:\n\n    vld search {package}\n"
            );
            return Err(error::VldError::NotInstalled(package.to_string()));
        }
    }
    Ok(())
}

// ─── install ─────────────────────────────────────────────────────────────────

fn cmd_install(
    packages: &[String],
    dry_run: bool,
    root: &Path,
) -> Result<(), error::VldError> {
    let db = db::Database::open(root)?;

    for pkg_arg in packages {
        let mut resolved_path: Option<PathBuf> = None;
        let direct_path = std::path::Path::new(pkg_arg);

        // 1. Direct path check
        if direct_path.exists() && pkg_arg.ends_with(".vldpkg") {
            resolved_path = Some(direct_path.to_path_buf());
        } else {
            // 2. Search in root repository /usr/share/veldra/packages/
            let search_dirs = vec![
                root.join("usr/share/veldra/packages"),
                root.join("var/cache/vld/packages"),
                PathBuf::from("/usr/share/veldra/packages"),
                PathBuf::from("/var/cache/vld/packages"),
            ];

            let candidates = vec![
                format!("{pkg_arg}.vldpkg"),
                format!("profile-{pkg_arg}.vldpkg"),
                format!("{pkg_arg}-0.1.0-x86_64.vldpkg"),
                format!("profile-{pkg_arg}-0.1.0-x86_64.vldpkg"),
            ];

            'search: for dir in &search_dirs {
                if !dir.exists() { continue; }
                for cand in &candidates {
                    let test_p = dir.join(cand);
                    if test_p.exists() {
                        resolved_path = Some(test_p);
                        break 'search;
                    }
                }
            }
        }

        if let Some(target_path) = resolved_path {
            let parsed = package::parse_package(&target_path)?;
            install::install(&db, &parsed, root, dry_run)?;
        } else {
            eprintln!("vld: package \"{pkg_arg}\" not found in local repositories.");
            eprintln!("     Search path: /usr/share/veldra/packages/");
            return Err(error::VldError::PackageNotFound(pkg_arg.clone()));
        }
    }
    Ok(())
}

// ─── remove ──────────────────────────────────────────────────────────────────

fn cmd_remove(
    packages: &[String],
    dry_run: bool,
    root: &Path,
) -> Result<(), error::VldError> {
    let db = db::Database::open(root)?;
    for name in packages {
        install::remove(&db, name, root, dry_run)?;
    }
    Ok(())
}

// ─── update / upgrade ────────────────────────────────────────────────────────

fn cmd_update() -> Result<(), error::VldError> {
    println!("vld: repository synchronisation is not yet implemented.");
    println!("     This will update the local package database from remote repositories.");
    Ok(())
}

fn cmd_upgrade(dry_run: bool) -> Result<(), error::VldError> {
    if dry_run {
        println!("vld: upgrade --dry-run: repository infrastructure not yet implemented.");
    } else {
        println!("vld: upgrade is not yet implemented.");
        println!("     Run 'vld update' first to sync repositories.");
    }
    Ok(())
}

// ─── list ─────────────────────────────────────────────────────────────────────

fn cmd_list(json: bool, root: &Path) -> Result<(), error::VldError> {
    use colored::Colorize;

    let db = db::Database::open(root)?;
    let packages = db.list_packages()?;

    if packages.is_empty() {
        println!("No packages installed.");
        return Ok(());
    }

    if json {
        let entries: Vec<serde_json::Value> = packages
            .iter()
            .map(|p| {
                serde_json::json!({
                    "name": p.name,
                    "version": p.version,
                    "epoch": p.epoch,
                    "description": p.description,
                    "source": p.source,
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&entries).unwrap_or_default());
        return Ok(());
    }

    println!(
        "{:<30} {:<15} {:<10} {}",
        "NAME".bold(),
        "VERSION".bold(),
        "SOURCE".bold(),
        "DESCRIPTION".bold()
    );
    for p in &packages {
        println!(
            "{:<30} {:<15} {:<10} {}",
            p.name, p.version, p.source,
            p.description.chars().take(50).collect::<String>()
        );
    }
    println!("\n{} package(s) installed.", packages.len());
    Ok(())
}

// ─── files ───────────────────────────────────────────────────────────────────

fn cmd_files(package: &str, root: &Path) -> Result<(), error::VldError> {
    let db = db::Database::open(root)?;
    let files = db.list_files(package)?;
    for f in &files {
        println!("{}", f.path);
    }
    Ok(())
}

// ─── owner ───────────────────────────────────────────────────────────────────

fn cmd_owner(path: &str, root: &Path) -> Result<(), error::VldError> {
    let db = db::Database::open(root)?;
    let owner = db.owner_of(path)?;
    println!("{path} is owned by {owner}");
    Ok(())
}

// ─── verify ──────────────────────────────────────────────────────────────────

fn cmd_verify(
    package: Option<&str>,
    all: bool,
    root: &Path,
) -> Result<(), error::VldError> {
    use colored::Colorize;

    let db = db::Database::open(root)?;

    if all || package.is_none() {
        println!("{}", "Verifying all installed packages...".bold());
        let clean = verify::verify_all(&db, root)?;
        if clean {
            println!("\n{}", "✓ All packages verified successfully.".green().bold());
        } else {
            println!("\n{}", "✗ Some packages have integrity issues.".red().bold());
            return Err(error::VldError::VerifyFailed(
                "multiple packages".into(),
                "see output above".into(),
            ));
        }
    } else if let Some(name) = package {
        let result = verify::verify_package(&db, name, root)?;
        verify::print_result(&result);
        if !result.is_clean() {
            return Err(error::VldError::VerifyFailed(
                name.to_string(),
                format!("{} missing, {} modified", result.missing.len(), result.modified.len()),
            ));
        }
    }
    Ok(())
}

// ─── clean ───────────────────────────────────────────────────────────────────

fn cmd_clean() -> Result<(), error::VldError> {
    println!("vld: cache cleanup is not yet implemented.");
    println!("     Cache will be stored at: ~/.cache/vld/");
    Ok(())
}

// ─── history ─────────────────────────────────────────────────────────────────

fn cmd_history(root: &Path) -> Result<(), error::VldError> {
    use colored::Colorize;

    let db = db::Database::open(root)?;
    let entries = db.transaction_history(50)?;

    if entries.is_empty() {
        println!("No transactions recorded.");
        return Ok(());
    }

    println!(
        "{:<5} {:<25} {:<10} {:<30} {}",
        "ID".bold(), "TIMESTAMP".bold(), "OPERATION".bold(), "PACKAGES".bold(), "OUTCOME".bold()
    );
    for e in &entries {
        println!(
            "{:<5} {:<25} {:<10} {:<30} {}",
            e.id, &e.timestamp[..19], e.operation, e.packages, e.outcome
        );
    }
    Ok(())
}

// ─── doctor ──────────────────────────────────────────────────────────────────

fn cmd_doctor() -> Result<(), error::VldError> {
    use colored::Colorize;

    println!("{}", "vld system diagnostics".bold());
    println!("{}", "=".repeat(50));

    let db_path = db::db_path(&PathBuf::from("/"));
    if db_path.exists() {
        println!("  {} Local database: {}", "✓".green(), db_path.display());
        if let Ok(db) = db::Database::open(&PathBuf::from("/")) {
            let count = db.list_packages().map(|p| p.len()).unwrap_or(0);
            println!("  {} {} package(s) installed", "✓".green(), count);
        }
    } else {
        println!("  {} Local database: not found (no packages installed)", "○".yellow());
    }

    // Check for vapp
    if which::which("vapp").is_ok() {
        println!("  {} vapp: {}", "✓".green(), which::which("vapp").unwrap().display());
    } else {
        println!("  {} vapp: not found in PATH", "○".yellow());
    }

    // Check for vsvc
    if which::which("vsvc").is_ok() {
        println!("  {} vsvc: {}", "✓".green(), which::which("vsvc").unwrap().display());
    } else {
        println!("  {} vsvc: not found in PATH (not yet implemented)", "○".yellow());
    }

    println!("\n{}", "=".repeat(50));
    println!("vld version: {}", env!("CARGO_PKG_VERSION"));
    Ok(())
}

// ─── repo ─────────────────────────────────────────────────────────────────────

fn cmd_repo(subcmd: cli::RepoSubcommand) -> Result<(), error::VldError> {
    match subcmd {
        cli::RepoSubcommand::List => {
            println!("Configured repositories:");
            println!("  [native]    https://repo.veldra.org/stable   (not yet available)");
            println!("  [flatpak]   https://flathub.org/              (planned)");
            println!("  [community] https://community.veldra.org/     (planned)");
            println!();
            println!("Repository infrastructure is not yet implemented.");
        }
        cli::RepoSubcommand::Enable { name } => {
            println!("vld: repo enable is not yet implemented (requested: {name})");
        }
        cli::RepoSubcommand::Disable { name } => {
            println!("vld: repo disable is not yet implemented (requested: {name})");
        }
    }
    Ok(())
}

// ─── source ──────────────────────────────────────────────────────────────────

fn cmd_source(subcmd: cli::SourceSubcommand) -> Result<(), error::VldError> {
    match subcmd {
        cli::SourceSubcommand::Build { recipe } => {
            let recipe_dir = PathBuf::from(&recipe);
            let recipe_file = recipe_dir.join("recipe.toml");
            if !recipe_file.exists() {
                return Err(error::VldError::InvalidPackage(format!(
                    "recipe.toml not found in {}",
                    recipe_dir.display()
                )));
            }

            let content = std::fs::read_to_string(&recipe_file)?;
            let manifest: package::Manifest = toml::from_str(&content)?;

            let files_dir = recipe_dir.join("files");
            if !files_dir.exists() {
                return Err(error::VldError::InvalidPackage(format!(
                    "files directory not found in {}",
                    recipe_dir.display()
                )));
            }

            let out_filename = format!(
                "{}-{}-{}.vldpkg",
                manifest.package.name, manifest.package.version, manifest.package.architecture
            );
            let out_path = recipe_dir.join(&out_filename);

            package::create_package(&manifest, &files_dir, None, &out_path)?;

            println!(
                "vld: successfully built package {}",
                out_path.display()
            );
        }
    }
    Ok(())
}
