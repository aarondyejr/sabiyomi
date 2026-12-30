use sabiyomi_core::error::{CoreError, ErrorKind};
use serde::Serialize;

/// What the frontend gets when a command fails.
#[derive(Debug, Serialize)]
pub struct AppError {
    kind: ErrorKind,
    message: String,
}

impl From<CoreError> for AppError {
    fn from(e: CoreError) -> Self {
        Self {
            kind: e.kind(),
            message: e.details(),
        }
    }
}
