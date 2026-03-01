use std::fmt;

/// Error type for the rusty-board server.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("hyper error: {0}")]
    Hyper(#[from] hyper::Error),

    #[error("HTTP error: {0}")]
    Http(#[from] http::Error),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("route not found: {0}")]
    NotFound(String),

    #[error("missing route parameter: {0}")]
    MissingParam(String),

    #[error("{0}")]
    Custom(String),
}

impl Error {
    pub fn custom(msg: impl fmt::Display) -> Self {
        Error::Custom(msg.to_string())
    }
}

/// Result alias using the server Error type.
pub type Result<T> = std::result::Result<T, Error>;
