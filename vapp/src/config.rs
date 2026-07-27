use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::error::VappError;

/// Main vapp configuration.
///
/// Loaded from (in order of priority):
/// 1. ~/.config/vapp/config.toml (user)
/// 2. /etc/vapp/config.toml (system)
/// 3. Built-in defaults
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub defaults: Defaults,

    #[serde(default)]
    pub cage: CageConfig,

    #[serde(default)]
    pub gamescope: GamescopeConfig,

    #[serde(default)]
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Defaults {
    /// Backend selection mode: "auto", "cage", "gamescope", "xorg"
    #[serde(default = "default_backend")]
    pub backend: String,

    /// Start PipeWire audio stack automatically
    #[serde(default = "default_true")]
    pub start_audio: bool,

    /// Start xdg-desktop-portal automatically
    #[serde(default = "default_true")]
    pub start_portals: bool,

    /// Optional notification daemon to start
    #[serde(default)]
    pub notification_daemon: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CageConfig {
    /// Enable XWayland support in Cage
    #[serde(default = "default_true")]
    pub xwayland: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GamescopeConfig {
    #[serde(default = "default_1920")]
    pub width: u32,

    #[serde(default = "default_1080")]
    pub height: u32,

    /// 0 = unlimited
    #[serde(default)]
    pub fps_limit: u32,

    /// fsr, nis, linear, nearest, pixel
    #[serde(default = "default_fsr")]
    pub upscale_filter: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_dir")]
    pub directory: String,

    /// Keep logs for the last N sessions
    #[serde(default = "default_50")]
    pub max_sessions: u32,
}

// Default value helpers
fn default_backend() -> String { "auto".into() }
fn default_true() -> bool { true }
fn default_1920() -> u32 { 1920 }
fn default_1080() -> u32 { 1080 }
fn default_fsr() -> String { "fsr".into() }
fn default_50() -> u32 { 50 }

fn default_log_dir() -> String {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("~/.local/share"))
        .join("vapp/logs")
        .to_string_lossy()
        .into()
}


impl Default for Defaults {
    fn default() -> Self {
        Self {
            backend: default_backend(),
            start_audio: true,
            start_portals: true,
            notification_daemon: String::new(),
        }
    }
}

impl Default for CageConfig {
    fn default() -> Self {
        Self { xwayland: true }
    }
}

impl Default for GamescopeConfig {
    fn default() -> Self {
        Self {
            width: 1920,
            height: 1080,
            fps_limit: 0,
            upscale_filter: "fsr".into(),
        }
    }
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            directory: default_log_dir(),
            max_sessions: 50,
        }
    }
}

impl Config {
    /// Load configuration from user file, system file, or defaults.
    pub fn load() -> Result<Self, VappError> {
        // Try user config first
        if let Some(config_dir) = dirs::config_dir() {
            let user_config = config_dir.join("vapp/config.toml");
            if user_config.exists() {
                let content = std::fs::read_to_string(&user_config)?;
                let config: Config = toml::from_str(&content)?;
                log::info!("Loaded user config from {}", user_config.display());
                return Ok(config);
            }
        }

        // Try system config
        let system_config = PathBuf::from("/etc/vapp/config.toml");
        if system_config.exists() {
            let content = std::fs::read_to_string(&system_config)?;
            let config: Config = toml::from_str(&content)?;
            log::info!("Loaded system config from {}", system_config.display());
            return Ok(config);
        }

        // Use defaults
        log::info!("No config file found, using defaults");
        Ok(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let cfg = Config::default();
        assert_eq!(cfg.defaults.backend, "auto");
        assert!(cfg.defaults.start_audio);
        assert!(cfg.defaults.start_portals);
        assert!(cfg.cage.xwayland);
        assert_eq!(cfg.gamescope.width, 1920);
        assert_eq!(cfg.gamescope.height, 1080);
        assert_eq!(cfg.gamescope.fps_limit, 0);
        assert_eq!(cfg.gamescope.upscale_filter, "fsr");
    }

    #[test]
    fn test_parse_minimal_config() {
        let toml_str = r#"
[defaults]
backend = "cage"
start_audio = false
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.defaults.backend, "cage");
        assert!(!cfg.defaults.start_audio);
        // Defaults should fill in unspecified fields
        assert!(cfg.defaults.start_portals);
    }

    #[test]
    fn test_parse_full_config() {
        let toml_str = r#"
[defaults]
backend = "gamescope"
start_audio = true
start_portals = false
notification_daemon = "mako"

[cage]
xwayland = false

[gamescope]
width = 2560
height = 1440
fps_limit = 144
upscale_filter = "nis"

[logging]
directory = "/tmp/vapp-logs"
max_sessions = 100
"#;
        let cfg: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(cfg.defaults.backend, "gamescope");
        assert!(!cfg.defaults.start_portals);
        assert_eq!(cfg.defaults.notification_daemon, "mako");
        assert!(!cfg.cage.xwayland);
        assert_eq!(cfg.gamescope.width, 2560);
        assert_eq!(cfg.gamescope.height, 1440);
        assert_eq!(cfg.gamescope.fps_limit, 144);
        assert_eq!(cfg.gamescope.upscale_filter, "nis");
        assert_eq!(cfg.logging.directory, "/tmp/vapp-logs");
        assert_eq!(cfg.logging.max_sessions, 100);
    }

    #[test]
    fn test_serialize_config() {
        let cfg = Config::default();
        let serialized = toml::to_string_pretty(&cfg).unwrap();
        assert!(serialized.contains("[defaults]"));
        assert!(serialized.contains("backend"));
    }
}
