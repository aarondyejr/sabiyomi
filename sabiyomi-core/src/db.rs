use std::path::Path;

use sqlx::{
    SqlitePool,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
};

use crate::error::{CoreError, Result};

/// Opens the database at `path`, creating it and updating its tables if needed.
pub async fn open(path: &Path) -> Result<SqlitePool> {
    let Some(parent) = path.parent() else {
        return Err(CoreError::InvalidParent(path.to_path_buf()));
    };
    tokio::fs::create_dir_all(parent).await?;

    let options = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal);

    let pool = SqlitePoolOptions::new().connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;

    Ok(pool)
}
