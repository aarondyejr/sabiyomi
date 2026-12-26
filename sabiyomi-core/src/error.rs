use thiserror::Error;

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("")]
    InvalidParent,
    #[error("")]
    InvalidPage,
    #[error(transparent)]
    Reqwest(#[from] reqwest::Error),
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, CoreError>;
