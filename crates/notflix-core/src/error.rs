use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

pub type Result<T> = std::result::Result<T, Error>;

/// Every failure the core can report. Serializes to `{ code, message }`, which
/// is the error shape the UI receives from any command.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    NotFound(String),
    #[error("{0}")]
    InvalidInput(String),
    /// A setting the operation needs is empty (for example the TMDB key).
    #[error("{0}")]
    NotConfigured(String),
    /// The library row exists but its file is unreachable (usually an unplugged drive).
    #[error("{0}")]
    FileUnavailable(String),
    #[error("{0}")]
    Player(String),
    /// A metadata service failed. The message never contains the request URL,
    /// because TMDB and OMDB keys are sent as query parameters.
    #[error("{0}")]
    Upstream(String),
    #[error("database error: {0}")]
    Database(#[from] sqlx::Error),
    #[error("database migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),
    #[error("file error: {0}")]
    Io(#[from] std::io::Error),
    #[error("invalid data: {0}")]
    Json(#[from] serde_json::Error),
}

impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        Error::Upstream(err.without_url().to_string())
    }
}

impl Error {
    pub fn code(&self) -> &'static str {
        match self {
            Error::NotFound(_) => "not_found",
            Error::InvalidInput(_) => "invalid_input",
            Error::NotConfigured(_) => "not_configured",
            Error::FileUnavailable(_) => "file_unavailable",
            Error::Player(_) => "player",
            Error::Upstream(_) => "upstream",
            Error::Database(_) | Error::Migration(_) => "database",
            Error::Io(_) => "io",
            Error::Json(_) => "invalid_data",
        }
    }
}

impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        let mut s = serializer.serialize_struct("Error", 2)?;
        s.serialize_field("code", self.code())?;
        s.serialize_field("message", &self.to_string())?;
        s.end()
    }
}
