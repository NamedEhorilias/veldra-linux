use std::path::PathBuf;

use crate::error::VappError;

/// Information about the current runtime environment.
#[derive(Debug, Clone)]
pub struct EnvironmentInfo {
    /// Whether we're already inside a graphical session (WAYLAND_DISPLAY or DISPLAY is set)
    pub in_graphical_session: bool,

    /// Current WAYLAND_DISPLAY if set
    pub wayland_display: Option<String>,

    /// Current DISPLAY (X11) if set
    pub x11_display: Option<String>,

    /// XDG_SESSION_TYPE if set (used in Phase 2 session type negotiation)
    #[allow(dead_code)]
    pub session_type: Option<String>,

    /// XDG_CURRENT_DESKTOP if set
    pub current_desktop: Option<String>,

    /// XDG_RUNTIME_DIR (used in Phase 2 for multi-seat support)
    #[allow(dead_code)]
    pub runtime_dir: Option<PathBuf>,

    /// Whether seatd socket exists
    pub seatd_available: bool,

    /// Whether elogind is running
    pub elogind_available: bool,

    /// Current user ID (reserved for multi-seat session isolation in Phase 2)
    #[allow(dead_code)]
    pub uid: u32,

    /// Whether --wayland hint was passed to force native Wayland app mode
    pub force_wayland: bool,
}

impl EnvironmentInfo {
    /// Human-readable description of the seat manager
    pub fn seat_manager_display(&self) -> &str {
        if self.seatd_available {
            "seatd (/run/seatd.sock)"
        } else if self.elogind_available {
            "elogind"
        } else {
            "not detected"
        }
    }

    /// Whether any seat manager is available
    pub fn has_seat_manager(&self) -> bool {
        self.seatd_available || self.elogind_available
    }
}

/// Detect the current runtime environment.
pub fn detect() -> Result<EnvironmentInfo, VappError> {
    let uid = nix::unistd::getuid().as_raw();

    let wayland_display = std::env::var("WAYLAND_DISPLAY").ok();
    let x11_display = std::env::var("DISPLAY").ok();
    let session_type = std::env::var("XDG_SESSION_TYPE").ok();
    let current_desktop = std::env::var("XDG_CURRENT_DESKTOP").ok();
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR").ok().map(PathBuf::from);

    let in_graphical_session = wayland_display.is_some() || x11_display.is_some();

    let seatd_available = PathBuf::from("/run/seatd.sock").exists();

    // Check for elogind via its runtime directory or bus name
    let elogind_available = PathBuf::from("/run/elogind").exists()
        || PathBuf::from("/run/systemd/seats").exists(); // elogind reuses this path

    Ok(EnvironmentInfo {
        in_graphical_session,
        wayland_display,
        x11_display,
        session_type,
        current_desktop,
        runtime_dir,
        seatd_available,
        elogind_available,
        uid,
        force_wayland: false,
    })
}

/// Resolve an application name to its binary path.
///
/// Checks:
/// 1. If it's already an absolute path, verify it exists
/// 2. Search PATH using `which`
/// 3. Check common Flatpak names
pub fn resolve_application(app: &str) -> Result<String, VappError> {
    // Check if it's an absolute path
    let path = PathBuf::from(app);
    if path.is_absolute() {
        if path.exists() {
            return Ok(app.to_string());
        }
        return Err(VappError::ApplicationNotFound(app.to_string()));
    }

    // Search in PATH
    if let Ok(found) = which::which(app) {
        return Ok(found.to_string_lossy().into());
    }

    // Check if it looks like a Flatpak app ID (contains dots)
    if app.contains('.')
        && let Ok(flatpak) = which::which("flatpak")
    {
        // Verify the Flatpak app is installed
        let output = std::process::Command::new(flatpak)
            .args(["info", app])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();

        if let Ok(status) = output
            && status.success()
        {
            return Ok(format!("flatpak run {app}"));
        }
    }

    Err(VappError::ApplicationNotFound(app.to_string()))
}

/// Ensure XDG_RUNTIME_DIR exists and has correct permissions.
pub fn ensure_runtime_dir() -> Result<PathBuf, VappError> {
    if let Ok(dir) = std::env::var("XDG_RUNTIME_DIR") {
        let path = PathBuf::from(&dir);
        if path.exists() {
            return Ok(path);
        }
    }

    // Create it manually if not set (fallback for systems without pam_rundir)
    let uid = nix::unistd::getuid().as_raw();
    let dir = PathBuf::from(format!("/run/user/{uid}"));

    if !dir.exists() {
        // We may not have permission to create /run/user/UID
        // Log a warning but try anyway
        log::warn!(
            "XDG_RUNTIME_DIR not set. Attempting to use {}",
            dir.display()
        );

        if std::fs::create_dir_all(&dir).is_err() {
            // Fallback to tmp
            let fallback = PathBuf::from(format!("/tmp/vapp-runtime-{uid}"));
            std::fs::create_dir_all(&fallback)?;

            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(&fallback, std::fs::Permissions::from_mode(0o700))?;
            }

            log::warn!("Using fallback runtime dir: {}", fallback.display());
            return Ok(fallback);
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))?;
        }
    }

    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_detect_environment() {
        // Should not panic even without graphical session
        let env = detect().unwrap();
        assert!(env.uid > 0 || env.uid == 0); // Always valid
    }

    #[test]
    fn test_resolve_known_binary() {
        // /bin/sh should always exist
        let result = resolve_application("sh");
        assert!(result.is_ok());
    }

    #[test]
    fn test_resolve_nonexistent_binary() {
        let result = resolve_application("totally-nonexistent-app-xyz-123");
        assert!(result.is_err());
        let err = result.unwrap_err();
        assert!(err.to_string().contains("not installed"));
    }

    #[test]
    fn test_resolve_absolute_path() {
        // /bin/sh should exist
        let result = resolve_application("/bin/sh");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "/bin/sh");
    }

    #[test]
    fn test_resolve_nonexistent_absolute() {
        let result = resolve_application("/nonexistent/path/to/app");
        assert!(result.is_err());
    }
}
