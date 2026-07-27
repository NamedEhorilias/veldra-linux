use thiserror::Error;

#[derive(Error, Debug)]
pub enum VldError {
    #[error("package \"{0}\" is not installed")]
    NotInstalled(String),

    #[error("package \"{0}\" is already installed (version {1})")]
    AlreadyInstalled(String, String),

    #[error("package file not found: {0}")]
    PackageNotFound(String),

    #[error("invalid package format: {0}")]
    InvalidPackage(String),

    #[error("database error: {0}")]
    Database(String),

    /// Reserved for config validation errors (used in Phase 3)
    #[allow(dead_code)]
    #[error("configuration error: {0}")]
    Config(String),

    #[error("install error: {0}")]
    Install(String),

    #[error("verification failed for {0}: {1}")]
    VerifyFailed(String, String),

    #[error("{0}")]
    Io(#[from] std::io::Error),

    #[error("toml parse error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
}
