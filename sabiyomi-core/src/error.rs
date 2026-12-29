use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("can't save to \"{}\": the path has no parent folder", .0.display())]
    InvalidParent(PathBuf),

    #[error("page filename has no usable extension: \"{0}\"")]
    InvalidPage(String),

    #[error("MangaDex is rate limiting us, try again in a bit")]
    RateLimited,

    #[error("page {page} failed after {attempts} tries: {source}")]
    PageFailed {
        page: usize,
        attempts: u32,
        source: reqwest::Error,
    },

    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Json(#[from] serde_json::Error),

    #[error(transparent)]
    Sqlite(#[from] sqlx::Error),

    #[error(transparent)]
    MigrateError(#[from] sqlx::migrate::MigrateError),
}

pub type Result<T> = std::result::Result<T, CoreError>;
