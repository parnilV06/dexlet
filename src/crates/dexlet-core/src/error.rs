//! Structured error types for `dexlet-core`.

use thiserror::Error;

/// Unified error type returned by `dexlet-core` operations.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Underlying SQLite database error.
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    /// Underlying filesystem or pipe I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    /// JSON serialization or deserialization error.
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    /// Invalid persisted configuration value.
    #[error("invalid configuration value for key '{key}': {reason}")]
    InvalidSetting { key: String, reason: String },
}

/// Convenience result alias for `dexlet-core`.
pub type CoreResult<T> = Result<T, CoreError>;
