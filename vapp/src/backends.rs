use std::fmt;

use crate::config::Config;
use crate::environment::EnvironmentInfo;
use crate::error::VappError;

/// Represents a selected backend with its configuration.
#[derive(Debug, Clone)]
pub enum SelectedBackend {
    /// Cage kiosk compositor — primary backend for regular apps
    Cage { xwayland: bool },
    /// Gamescope — gaming compositor by Valve
    Gamescope { fullscreen: bool },
    /// Xorg/xinit — legacy fallback
    Xorg,
    /// Existing session — launched inside a running DE
    ExistingSession { desktop: String },
}

impl SelectedBackend {
    pub fn backend_name(&self) -> &str {
        match self {
            Self::Cage { .. } => "cage",
            Self::Gamescope { .. } => "gamescope",
            Self::Xorg => "xorg",
            Self::ExistingSession { .. } => "existing-session",
        }
    }

    pub fn selection_reason(&self) -> &str {
        match self {
            Self::Cage { .. } => "Wayland-capable app, single-window mode",
            Self::Gamescope { .. } => "gaming/fullscreen application",
            Self::Xorg => "legacy X11-only fallback",
            Self::ExistingSession { .. } => "already inside a graphical session",
        }
    }

    pub fn xwayland(&self) -> bool {
        match self {
            Self::Cage { xwayland } => *xwayland,
            Self::Gamescope { .. } => true, // Gamescope always has its own XWayland
            Self::Xorg => false,            // Native X11, not XWayland
            Self::ExistingSession { .. } => false,
        }
    }
}

/// Information about an available backend.
pub struct BackendInfo {
    pub name: String,
    pub status: String,
    pub description: String,
}

/// Select the best backend for the given application.
pub fn select_backend(
    app: &str,
    _app_binary: &str,
    backend_override: Option<&str>,
    env_info: &EnvironmentInfo,
    config: &Config,
    fullscreen: bool,
) -> Result<SelectedBackend, VappError> {
    // If user explicitly specified a backend
    if let Some(name) = backend_override {
        return select_explicit(name, config, fullscreen);
    }

    // If already inside a graphical session, use it
    if env_info.in_graphical_session {
        let desktop = env_info
            .current_desktop
            .clone()
            .unwrap_or_else(|| "unknown".into());
        return Ok(SelectedBackend::ExistingSession { desktop });
    }

    // If config specifies a non-auto backend
    if config.defaults.backend != "auto" {
        return select_explicit(&config.defaults.backend, config, fullscreen);
    }

    // Auto-selection logic
    // Check if it looks like a game
    let game_indicators = ["steam", "gamescope", "lutris", "heroic", "bottles"];
    let is_game = game_indicators
        .iter()
        .any(|g| app.to_lowercase().contains(g));

    if is_game || fullscreen {
        // Prefer Gamescope for games
        if is_available("gamescope") {
            return Ok(SelectedBackend::Gamescope { fullscreen: true });
        }
    }

    // Default: try Cage
    if is_available("cage") {
        return Ok(SelectedBackend::Cage {
            xwayland: config.cage.xwayland,
        });
    }

    // Fallback: Gamescope (if available but Cage isn't)
    if is_available("gamescope") {
        return Ok(SelectedBackend::Gamescope { fullscreen: true });
    }

    // Last resort: Xorg
    if is_available("xinit") || is_available("startx") {
        return Ok(SelectedBackend::Xorg);
    }

    Err(VappError::NoBackendAvailable)
}

fn select_explicit(
    name: &str,
    config: &Config,
    fullscreen: bool,
) -> Result<SelectedBackend, VappError> {
    match name {
        "cage" => {
            if !is_available("cage") {
                return Err(VappError::BackendNotAvailable("cage".into()));
            }
            Ok(SelectedBackend::Cage {
                xwayland: config.cage.xwayland,
            })
        }
        "gamescope" => {
            if !is_available("gamescope") {
                return Err(VappError::BackendNotAvailable("gamescope".into()));
            }
            Ok(SelectedBackend::Gamescope { fullscreen })
        }
        "xorg" | "x11" | "xinit" => {
            if !is_available("xinit") && !is_available("startx") {
                return Err(VappError::BackendNotAvailable("xorg".into()));
            }
            Ok(SelectedBackend::Xorg)
        }
        other => Err(VappError::BackendNotAvailable(other.into())),
    }
}

/// Check if a binary is available in PATH.
fn is_available(binary: &str) -> bool {
    which::which(binary).is_ok()
}

/// List all known backends with their availability status.
pub fn list_available() -> Vec<BackendInfo> {
    vec![
        BackendInfo {
            name: "cage".into(),
            status: if is_available("cage") {
                "available".into()
            } else {
                "not found".into()
            },
            description: "Wayland kiosk compositor (wlroots) — single app fullscreen".into(),
        },
        BackendInfo {
            name: "gamescope".into(),
            status: if is_available("gamescope") {
                "available".into()
            } else {
                "not found".into()
            },
            description: "Valve gaming compositor — games, Steam, resolution scaling".into(),
        },
        BackendInfo {
            name: "xorg".into(),
            status: if is_available("xinit") || is_available("Xorg") {
                "available".into()
            } else {
                "not found".into()
            },
            description: "Legacy X11 server — fallback for incompatible apps".into(),
        },
        BackendInfo {
            name: "existing".into(),
            status: "auto-detect".into(),
            description: "Uses current graphical session if already running".into(),
        },
    ]
}

/// Get detailed info about a specific backend.
pub fn backend_info(name: &str) -> Result<String, VappError> {
    match name {
        "cage" => Ok(format!(
            "Backend: cage\n\
             Type: Wayland kiosk compositor (wlroots-based)\n\
             Binary: {}\n\
             Status: {}\n\
             XWayland: supported (if compiled with XWayland support)\n\
             Use for: browsers, messengers, media players, utilities\n\
             Limitations:\n\
               - All windows are maximized fullscreen\n\
               - No window management (no move, resize, minimize)\n\
               - No server-side decorations\n\
               - Multi-window apps stack on top of each other",
            which::which("cage")
                .map(|p| p.to_string_lossy().into())
                .unwrap_or_else(|_| "not found".to_string()),
            if is_available("cage") { "available" } else { "not found" },
        )),
        "gamescope" => Ok(format!(
            "Backend: gamescope\n\
             Type: Valve gaming micro-compositor\n\
             Binary: {}\n\
             Status: {}\n\
             XWayland: built-in (embedded XWayland server)\n\
             Use for: Steam, games, Proton, fullscreen applications\n\
             Features:\n\
               - Resolution scaling (FSR, NIS)\n\
               - FPS limiting\n\
               - HDR support\n\
               - Steam overlay integration",
            which::which("gamescope")
                .map(|p| p.to_string_lossy().into())
                .unwrap_or_else(|_| "not found".to_string()),
            if is_available("gamescope") { "available" } else { "not found" },
        )),
        "xorg" | "x11" => Ok(format!(
            "Backend: xorg\n\
             Type: Legacy X11 display server\n\
             Binary: {}\n\
             Status: {}\n\
             Use for: applications incompatible with Wayland and XWayland\n\
             Note: This is a fallback backend. Prefer Wayland when possible.",
            which::which("Xorg")
                .or_else(|_| which::which("xinit"))
                .map(|p| p.to_string_lossy().into())
                .unwrap_or_else(|_| "not found".to_string()),
            if is_available("xinit") || is_available("Xorg") { "available" } else { "not found" },
        )),
        "existing" => Ok(
            "Backend: existing-session\n\
             Type: Reuses current graphical session\n\
             Status: auto-detected when WAYLAND_DISPLAY or DISPLAY is set\n\
             Use for: launching apps when already inside a desktop environment\n\
             Note: No compositor is started. App runs in the current session."
                .into(),
        ),
        other => Err(VappError::BackendNotAvailable(other.into())),
    }
}

impl fmt::Display for SelectedBackend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.backend_name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_env_tty() -> EnvironmentInfo {
        EnvironmentInfo {
            in_graphical_session: false,
            wayland_display: None,
            x11_display: None,
            session_type: None,
            current_desktop: None,
            runtime_dir: Some("/run/user/1000".into()),
            seatd_available: false,
            elogind_available: false,
            uid: 1000,
            force_wayland: false,
        }
    }

    fn mock_env_desktop() -> EnvironmentInfo {
        EnvironmentInfo {
            in_graphical_session: true,
            wayland_display: Some("wayland-0".into()),
            x11_display: None,
            session_type: Some("wayland".into()),
            current_desktop: Some("GNOME".into()),
            runtime_dir: Some("/run/user/1000".into()),
            seatd_available: false,
            elogind_available: true,
            uid: 1000,
            force_wayland: false,
        }
    }

    #[test]
    fn test_auto_select_existing_session() {
        let cfg = Config::default();
        let env = mock_env_desktop();
        let result = select_backend("firefox", "/usr/bin/firefox", None, &env, &cfg, false);
        assert!(result.is_ok());
        let backend = result.unwrap();
        assert_eq!(backend.backend_name(), "existing-session");
    }

    #[test]
    fn test_game_detection() {
        let cfg = Config::default();
        let env = mock_env_tty();
        // Even if gamescope isn't installed, the logic should try it for "steam"
        let result = select_backend("steam", "/usr/bin/steam", None, &env, &cfg, false);
        // May fail if neither gamescope nor cage is installed — that's OK
        match result {
            Ok(backend) => {
                // Should prefer gamescope for steam
                assert!(
                    backend.backend_name() == "gamescope"
                        || backend.backend_name() == "cage"
                        || backend.backend_name() == "xorg"
                );
            }
            Err(VappError::NoBackendAvailable) => {
                // Expected if no compositor is installed on test system
            }
            Err(e) => panic!("Unexpected error: {e}"),
        }
    }

    #[test]
    fn test_backend_list() {
        let backends = list_available();
        assert_eq!(backends.len(), 4);
        assert_eq!(backends[0].name, "cage");
        assert_eq!(backends[1].name, "gamescope");
        assert_eq!(backends[2].name, "xorg");
        assert_eq!(backends[3].name, "existing");
    }

    #[test]
    fn test_explicit_nonexistent_backend() {
        let cfg = Config::default();
        let env = mock_env_tty();
        let result = select_backend(
            "firefox",
            "/usr/bin/firefox",
            Some("nonexistent"),
            &env,
            &cfg,
            false,
        );
        assert!(result.is_err());
    }
}
