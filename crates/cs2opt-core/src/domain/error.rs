use thiserror::Error;

#[derive(Debug, Error)]
pub enum OptError {
    #[error("registry error at {path}: {message}")]
    Registry { path: String, message: String },

    #[error("command `{command}` failed: {message}")]
    Command { command: String, message: String },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("not found: {0}")]
    NotFound(String),

    /// A safety precondition failed (e.g. CS2/Steam is running, not elevated,
    /// backup could not be written). Nothing was changed.
    #[error("precondition failed: {0}")]
    Precondition(String),

    /// The module does not apply to this machine (e.g. < 16 GB RAM).
    #[error("skipped: {0}")]
    NotApplicable(String),

    #[error("unsupported on this platform")]
    Unsupported,

    #[error("{0}")]
    Other(String),
}

pub type OptResult<T> = Result<T, OptError>;

impl OptError {
    pub fn registry(path: impl Into<String>, message: impl std::fmt::Display) -> Self {
        OptError::Registry { path: path.into(), message: message.to_string() }
    }
    pub fn command(command: impl Into<String>, message: impl std::fmt::Display) -> Self {
        OptError::Command { command: command.into(), message: message.to_string() }
    }
}
