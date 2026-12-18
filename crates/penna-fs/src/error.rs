use std::path::PathBuf;

use thiserror::Error;

/// Errors produced by `penna-fs` I/O, configuration, and watcher operations.
#[derive(Debug, Error)]
pub enum FsError {
    /// Target path has no parent directory or filename.
    #[error("invalid document path: {}", .0.display())]
    InvalidPath(PathBuf),

    /// Underlying I/O failure.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// Atomic temporary file persistence failure.
    #[error("atomic persist failed: {0}")]
    Persist(#[from] tempfile::PersistError),

    /// Document bytes are not valid UTF-8.
    #[error("document is not valid UTF-8: {0}")]
    Utf8(#[from] std::string::FromUtf8Error),

    /// File watcher initialization or registration failed.
    #[error("file watcher error: {0}")]
    Watch(String),

    /// Configuration TOML parsing failed.
    #[error("config parse error: {0}")]
    TomlDe(#[from] toml::de::Error),

    /// Configuration TOML serialization failed.
    #[error("config serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),
}
