use std::{error::Error as _, path::PathBuf};

use reqwest::StatusCode;
use serde::Serialize;
use thiserror::Error;

/// What went wrong, as far as the person reading is concerned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ErrorKind {
    Offline,
    RateLimited,
    /// MangaDex is down, or too slow to answer.
    Unavailable,
    NotFound,
    /// The disk or the database.
    Storage,
    Unknown,
}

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

impl CoreError {
    pub fn kind(&self) -> ErrorKind {
        match self {
            Self::RateLimited => ErrorKind::RateLimited,
            // The chapter is there, only this page's server had a problem.
            Self::PageFailed { source, .. } => match request_kind(source) {
                ErrorKind::NotFound => ErrorKind::Unavailable,
                kind => kind,
            },
            Self::Reqwest(e) => request_kind(e),
            Self::InvalidParent(_) | Self::Io(_) | Self::Sqlite(_) | Self::MigrateError(_) => {
                ErrorKind::Storage
            }
            Self::InvalidPage(_) | Self::Json(_) => ErrorKind::Unknown,
        }
    }

    /// True if a newer Sabiyomi has already changed this library.
    pub fn is_from_newer_version(&self) -> bool {
        matches!(
            self,
            Self::MigrateError(sqlx::migrate::MigrateError::VersionMissing(_))
        )
    }

    /// The message with every cause behind it, for bug reports.
    pub fn details(&self) -> String {
        let mut details = self.to_string();
        let mut cause = self.source();

        while let Some(e) = cause {
            let message = e.to_string();
            if !details.contains(&message) {
                details.push_str(&format!("\nCaused by: {message}"));
            }
            cause = e.source();
        }

        details
    }
}

fn request_kind(e: &reqwest::Error) -> ErrorKind {
    match e.status() {
        Some(StatusCode::TOO_MANY_REQUESTS) => ErrorKind::RateLimited,
        Some(StatusCode::NOT_FOUND) => ErrorKind::NotFound,
        Some(status) if status.is_server_error() => ErrorKind::Unavailable,
        Some(_) => ErrorKind::Unknown,
        None if e.is_connect() => ErrorKind::Offline,
        None if e.is_timeout() => ErrorKind::Unavailable,
        None if e.is_decode() => ErrorKind::Unknown,
        // The connection dropped partway.
        None if e.is_request() || e.is_body() => ErrorKind::Offline,
        None => ErrorKind::Unknown,
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::any};

    use super::*;
    use crate::mangadex::client::Core;

    async fn error_for(response: ResponseTemplate) -> CoreError {
        let api = MockServer::start().await;
        Mock::given(any()).respond_with(response).mount(&api).await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();
        core.client = reqwest::Client::builder()
            .timeout(Duration::from_millis(300))
            .build()
            .unwrap();

        core.fetch_manga("manga-1", None).await.unwrap_err()
    }

    #[tokio::test]
    async fn tells_mangadex_problems_apart() {
        for (status, kind) in [
            (404, ErrorKind::NotFound),
            (429, ErrorKind::RateLimited),
            (503, ErrorKind::Unavailable),
            (400, ErrorKind::Unknown),
        ] {
            let error = error_for(ResponseTemplate::new(status)).await;
            assert_eq!(error.kind(), kind, "{status}");
        }
    }

    #[tokio::test]
    async fn too_slow_is_unavailable() {
        let error = error_for(ResponseTemplate::new(200).set_delay(Duration::from_secs(2))).await;

        assert_eq!(error.kind(), ErrorKind::Unavailable);
    }

    #[tokio::test]
    async fn an_answer_that_makes_no_sense_is_unknown() {
        let error = error_for(ResponseTemplate::new(200).set_body_string("<html>")).await;

        assert_eq!(error.kind(), ErrorKind::Unknown);
    }

    #[tokio::test]
    async fn no_connection_is_offline_and_says_why() {
        let mut core = Core::new().unwrap();
        // Nothing listens on port 1.
        core.base_url = String::from("http://127.0.0.1:1");

        let error = core.fetch_manga("manga-1", None).await.unwrap_err();

        assert_eq!(error.kind(), ErrorKind::Offline);
        assert!(error.details().contains("Caused by"));
    }

    #[test]
    fn a_full_disk_is_storage() {
        let error = CoreError::Io(std::io::Error::from(std::io::ErrorKind::StorageFull));

        assert_eq!(error.kind(), ErrorKind::Storage);
    }
}
