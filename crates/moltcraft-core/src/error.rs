//! Typed errors for moltcraft-core. No panics: everything fallible returns `Result`.

use thiserror::Error;

#[derive(Debug, Error)]
pub enum MoltError {
    #[error("store error: {0}")]
    Store(String),
    #[error("http error: {0}")]
    Http(String),
    #[error("invalid input: {0}")]
    Invalid(String),
    #[error("blocked: {0}")]
    Blocked(String),
    #[error("rate limited, retry after {0}s")]
    RateLimited(u64),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("io error: {0}")]
    Io(String),
}

impl From<rusqlite::Error> for MoltError {
    fn from(e: rusqlite::Error) -> Self {
        MoltError::Store(e.to_string())
    }
}

impl From<std::io::Error> for MoltError {
    fn from(e: std::io::Error) -> Self {
        MoltError::Io(e.to_string())
    }
}

impl From<serde_json::Error> for MoltError {
    fn from(e: serde_json::Error) -> Self {
        MoltError::Invalid(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, MoltError>;
