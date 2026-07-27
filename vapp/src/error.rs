use thiserror::Error;

#[derive(Error, Debug)]
pub enum VappError {
    #[error("vapp must not be run as root. Graphical applications should run as a regular user.")]
    RootForbidden,

    #[error("application \"{0}\" is not installed.\n\nInstall it with:\n\n    vld install {0}\n")]
    ApplicationNotFound(String),

    #[error("backend \"{0}\" is not available. Run 'vapp doctor' for details.")]
    BackendNotAvailable(String),

    #[error("no suitable backend found. Install veldra-graphical-runtime:\n\n    vld install veldra-graphical-runtime\n")]
    NoBackendAvailable,

    #[error("seat manager not available. Ensure seatd or elogind is running.\n\n    vsvc start seatd\n")]
    NoSeatManager,

    #[error("session \"{0}\" not found")]
    SessionNotFound(String),

    /// Reserved for config validation errors (used in Phase 2)
    #[allow(dead_code)]
    #[error("configuration error: {0}")]
    Config(String),

    #[error("launch failed: {0}")]
    Launch(String),

    #[error("{0}")]
    Io(#[from] std::io::Error),

    #[error("toml parse error: {0}")]
    Toml(#[from] toml::de::Error),
}
