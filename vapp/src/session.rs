use std::path::{Path, PathBuf};
use std::process::Command;

use crate::backends::SelectedBackend;
use crate::config::Config;
use crate::environment::{self, EnvironmentInfo};
use crate::error::VappError;

/// Active session info (for listing).
pub struct SessionInfo {
    pub id: String,
    pub application: String,
    pub backend: String,
    pub started: String,
}

/// Represents a vapp session that can be launched.
pub struct Session {
    pub id: String,
    pub application: String,
    pub backend: SelectedBackend,
    pub config: Config,
    pub env_info: EnvironmentInfo,
}

impl Session {
    pub fn new(
        application: String,
        backend: SelectedBackend,
        config: Config,
        env_info: EnvironmentInfo,
    ) -> Self {
        let id = uuid::Uuid::new_v4().to_string();
        Self {
            id,
            application,
            backend,
            config,
            env_info,
        }
    }

    /// Launch the graphical session.
    pub fn launch(&self, app_binary: &str, extra_args: &[String]) -> Result<(), VappError> {
        // Pre-flight: seat manager required for new graphical sessions from TTY.
        // Existing-session backend reuses the current compositor, so no seat needed.
        if !self.env_info.in_graphical_session
            && !matches!(self.backend, SelectedBackend::ExistingSession { .. })
            && !self.env_info.has_seat_manager()
        {
            return Err(VappError::NoSeatManager);
        }

        // Ensure runtime dir
        let runtime_dir = environment::ensure_runtime_dir()?;

        // Create log directory
        let log_dir = self.log_dir()?;
        std::fs::create_dir_all(&log_dir)?;

        // Write session metadata
        self.write_session_file(&runtime_dir)?;

        // Build the launch command depending on backend
        let result = match &self.backend {
            SelectedBackend::Cage { xwayland } => {
                self.launch_cage(app_binary, extra_args, *xwayland, &runtime_dir)
            }
            SelectedBackend::Gamescope { fullscreen } => {
                self.launch_gamescope(app_binary, extra_args, *fullscreen, &runtime_dir)
            }
            SelectedBackend::Xorg => self.launch_xorg(app_binary, extra_args, &runtime_dir),
            SelectedBackend::ExistingSession { desktop } => {
                self.launch_existing(app_binary, extra_args, desktop)
            }
        };

        // Cleanup session file
        self.remove_session_file(&runtime_dir);

        result
    }

    fn launch_cage(
        &self,
        app_binary: &str,
        extra_args: &[String],
        _xwayland: bool,
        runtime_dir: &Path,
    ) -> Result<(), VappError> {
        let log_file = self.log_dir()?.join("session.log");

        // Build wrapper script that:
        // 1. Sets environment variables
        // 2. Starts PipeWire if configured
        // 3. Starts portals if configured
        // 4. Launches cage with the app
        // 5. Cleans up on exit via trap
        let mut script = String::new();
        script.push_str("#!/bin/sh\n");
        script.push_str("set -e\n");
        script.push_str(&format!(
            "export XDG_RUNTIME_DIR=\"{}\"\n",
            runtime_dir.display()
        ));
        script.push_str("export XDG_SESSION_TYPE=wayland\n");
        script.push_str("export XDG_CURRENT_DESKTOP=cage\n");
        script.push_str("export ELECTRON_OZONE_PLATFORM_HINT=auto\n");

        // Select seat backend
        if std::path::Path::new("/run/seatd.sock").exists() {
            script.push_str("export LIBSEAT_BACKEND=seatd\n");
        } else {
            script.push_str("export LIBSEAT_BACKEND=logind\n");
        }

        script.push_str("\n# Terminate all background processes on exit\n");
        script.push_str("cleanup() {\n");
        script.push_str("  kill $(jobs -p) 2>/dev/null || true\n");
        script.push_str("}\n");
        script.push_str("trap cleanup EXIT INT TERM\n\n");

        // Start audio if configured
        if self.config.defaults.start_audio {
            script.push_str("# Start audio stack\n");
            script.push_str("if command -v pipewire >/dev/null 2>&1; then\n");
            script.push_str("  pipewire &\n");
            script.push_str("  sleep 0.3\n");
            script.push_str("  command -v wireplumber >/dev/null 2>&1 && wireplumber &\n");
            script.push_str("  command -v pipewire-pulse >/dev/null 2>&1 && pipewire-pulse &\n");
            script.push_str("fi\n\n");
        }

        // Start portals if configured
        if self.config.defaults.start_portals {
            script.push_str("# Start desktop portals\n");
            script.push_str(
                "for portal_path in /usr/libexec /usr/lib; do\n\
                 \x20 [ -x \"$portal_path/xdg-desktop-portal\" ] && \"$portal_path/xdg-desktop-portal\" &\n\
                 \x20 [ -x \"$portal_path/xdg-desktop-portal-gtk\" ] && \"$portal_path/xdg-desktop-portal-gtk\" &\n\
                 done\n\n",
            );
        }

        // Start notification daemon if configured
        if !self.config.defaults.notification_daemon.is_empty() {
            script.push_str(&format!(
                "command -v {} >/dev/null 2>&1 && {} &\n\n",
                self.config.defaults.notification_daemon, self.config.defaults.notification_daemon,
            ));
        }

        // Launch cage with the application
        script.push_str(&format!(
            "# Launch compositor\nexec cage -d -- {}",
            app_binary
        ));
        for arg in extra_args {
            script.push(' ');
            script.push_str(&shell_escape(arg));
        }
        script.push('\n');

        // Write wrapper script
        let script_path = self.log_dir()?.join("launch.sh");
        std::fs::write(&script_path, &script)?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&script_path, std::fs::Permissions::from_mode(0o700))?;
        }

        let stderr_log = self.log_dir()?.join("session-stderr.log");

        // Execute inside a D-Bus user session for portal and service access
        let status = if which::which("dbus-run-session").is_ok() {
            Command::new("dbus-run-session")
                .arg("--")
                .arg(&script_path)
                .stdout(std::fs::File::create(&log_file)?)
                .stderr(std::fs::File::create(&stderr_log)?)
                .status()
                .map_err(|e| {
                    VappError::Launch(format!("failed to execute dbus-run-session: {e}"))
                })?
        } else {
            // Fallback: run without dbus-run-session (portals and some services won't work)
            log::warn!("dbus-run-session not found — launching without D-Bus user session");
            Command::new(&script_path)
                .stdout(std::fs::File::create(&log_file)?)
                .stderr(std::fs::File::create(&stderr_log)?)
                .status()
                .map_err(|e| {
                    VappError::Launch(format!("failed to execute session script: {e}"))
                })?
        };

        if !status.success() {
            log::warn!("Session exited with status: {status}");
        }

        Ok(())
    }

    fn launch_gamescope(
        &self,
        app_binary: &str,
        extra_args: &[String],
        fullscreen: bool,
        _runtime_dir: &Path,
    ) -> Result<(), VappError> {
        let mut cmd = Command::new("gamescope");

        if fullscreen {
            cmd.arg("-f");
        }

        cmd.args([
            "-w",
            &self.config.gamescope.width.to_string(),
            "-h",
            &self.config.gamescope.height.to_string(),
        ]);

        if self.config.gamescope.fps_limit > 0 {
            cmd.args(["-r", &self.config.gamescope.fps_limit.to_string()]);
        }

        cmd.arg("--");
        cmd.arg(app_binary);
        cmd.args(extra_args);

        let status = cmd
            .status()
            .map_err(|e| VappError::Launch(format!("failed to launch gamescope: {e}")))?;

        if !status.success() {
            log::warn!("Gamescope exited with status: {status}");
        }

        Ok(())
    }

    fn launch_xorg(
        &self,
        app_binary: &str,
        extra_args: &[String],
        _runtime_dir: &Path,
    ) -> Result<(), VappError> {
        let mut cmd = Command::new("xinit");
        cmd.arg(app_binary);
        cmd.args(extra_args);
        cmd.args(["--", ":99"]); // Use :99 to avoid conflicts with existing displays

        let status = cmd
            .status()
            .map_err(|e| VappError::Launch(format!("failed to launch xinit: {e}")))?;

        if !status.success() {
            log::warn!("xinit exited with status: {status}");
        }

        Ok(())
    }

    fn launch_existing(
        &self,
        app_binary: &str,
        extra_args: &[String],
        desktop: &str,
    ) -> Result<(), VappError> {
        log::info!("Launching inside existing {desktop} session");

        let mut cmd = Command::new(app_binary);

        // Forward the display sockets from the current environment
        if let Some(ref wd) = self.env_info.wayland_display {
            cmd.env("WAYLAND_DISPLAY", wd);
        }
        if let Some(ref xd) = self.env_info.x11_display {
            cmd.env("DISPLAY", xd);
        }

        cmd.args(extra_args);

        let status = cmd
            .status()
            .map_err(|e| VappError::Launch(format!("failed to launch application: {e}")))?;

        if !status.success() {
            log::warn!("Application exited with status: {status}");
        }

        Ok(())
    }

    fn log_dir(&self) -> Result<PathBuf, VappError> {
        let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
        Ok(base.join("vapp").join("sessions").join(&self.id))
    }

    fn write_session_file(&self, runtime_dir: &Path) -> Result<(), VappError> {
        let session_dir = runtime_dir.join("vapp");
        std::fs::create_dir_all(&session_dir)?;

        let session_file = session_dir.join(&self.id);
        let content = format!(
            "application={}\nbackend={}\nstarted={}\npid={}\n",
            self.application,
            self.backend.backend_name(),
            chrono::Local::now().to_rfc3339(),
            std::process::id(),
        );
        std::fs::write(&session_file, content)?;
        Ok(())
    }

    fn remove_session_file(&self, runtime_dir: &Path) {
        let session_file = runtime_dir.join("vapp").join(&self.id);
        let _ = std::fs::remove_file(session_file);
    }
}

/// List active sessions from XDG_RUNTIME_DIR/vapp/
pub fn list_sessions() -> Result<Vec<SessionInfo>, VappError> {
    let uid = nix::unistd::getuid().as_raw();
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(format!("/run/user/{uid}")));

    let session_dir = runtime_dir.join("vapp");
    if !session_dir.exists() {
        return Ok(vec![]);
    }

    let mut sessions = vec![];
    for entry in std::fs::read_dir(&session_dir)? {
        let entry = entry?;
        if entry.file_type()?.is_file()
            && let Ok(content) = std::fs::read_to_string(entry.path())
        {
            let mut app = String::new();
            let mut backend = String::new();
            let mut started = String::new();

            for line in content.lines() {
                if let Some(val) = line.strip_prefix("application=") {
                    app = val.to_string();
                } else if let Some(val) = line.strip_prefix("backend=") {
                    backend = val.to_string();
                } else if let Some(val) = line.strip_prefix("started=") {
                    started = val.to_string();
                }
            }

            sessions.push(SessionInfo {
                id: entry.file_name().to_string_lossy().into(),
                application: app,
                backend,
                started,
            });
        }
    }

    Ok(sessions)
}

/// Get the log file path for a session.
pub fn session_log_path(session_id: &str) -> Result<PathBuf, VappError> {
    let base = dirs::data_local_dir().unwrap_or_else(|| PathBuf::from("/tmp"));
    Ok(base
        .join("vapp")
        .join("sessions")
        .join(session_id)
        .join("session.log"))
}

/// Stop a running session by sending SIGTERM to the recorded PID.
pub fn stop_session(session_id: &str) -> Result<(), VappError> {
    let uid = nix::unistd::getuid().as_raw();
    let runtime_dir = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(format!("/run/user/{uid}")));

    let session_file = runtime_dir.join("vapp").join(session_id);
    if !session_file.exists() {
        return Err(VappError::SessionNotFound(session_id.into()));
    }

    let content = std::fs::read_to_string(&session_file)?;
    for line in content.lines() {
        if let Some(pid_str) = line.strip_prefix("pid=")
            && let Ok(pid) = pid_str.parse::<i32>()
        {
            let _ = nix::sys::signal::kill(
                nix::unistd::Pid::from_raw(pid),
                nix::sys::signal::Signal::SIGTERM,
            );
        }
    }

    let _ = std::fs::remove_file(&session_file);
    Ok(())
}

/// Escape a string for safe use in shell scripts.
fn shell_escape(s: &str) -> String {
    if s.chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '/' || c == '.')
    {
        s.to_string()
    } else {
        format!("'{}'", s.replace('\'', "'\\''"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backends::SelectedBackend;
    use crate::config::Config;
    use crate::environment::EnvironmentInfo;

    fn mock_env() -> EnvironmentInfo {
        EnvironmentInfo {
            in_graphical_session: false,
            wayland_display: None,
            x11_display: None,
            session_type: None,
            current_desktop: None,
            runtime_dir: None,
            seatd_available: false,
            elogind_available: false,
            uid: 1000,
            force_wayland: false,
        }
    }

    #[test]
    fn test_shell_escape_simple() {
        assert_eq!(shell_escape("firefox"), "firefox");
        assert_eq!(shell_escape("/usr/bin/firefox"), "/usr/bin/firefox");
        assert_eq!(shell_escape("--some-flag"), "--some-flag");
    }

    #[test]
    fn test_shell_escape_special() {
        assert_eq!(shell_escape("hello world"), "'hello world'");
        assert_eq!(shell_escape("test's"), "'test'\\''s'");
    }

    #[test]
    fn test_session_creation() {
        let backend = SelectedBackend::Cage { xwayland: true };
        let config = Config::default();
        let session = Session::new("firefox".to_string(), backend, config, mock_env());

        assert_eq!(session.application, "firefox");
        assert!(!session.id.is_empty());
        assert_eq!(session.id.len(), 36); // UUID v4 format
    }
}
