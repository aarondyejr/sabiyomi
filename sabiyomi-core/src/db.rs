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

#[cfg(test)]
mod tests {
    use tempfile::tempdir;

    use super::*;
    use crate::error::ErrorKind;

    /// If this fails, existing libraries won't open. Never edit a migration that's been
    /// released, add a new one. If you didn't edit it, check its line endings.
    #[test]
    fn migrations_never_change() {
        let checksums: Vec<String> = sqlx::migrate!()
            .iter()
            .map(|migration| {
                let start = &migration.checksum[..8];
                start.iter().map(|byte| format!("{byte:02x}")).collect()
            })
            .collect();

        assert_eq!(
            checksums,
            ["9fe54bfaf3b5b579", "7556adb78680c0a6", "315c94c1af35b5ca"]
        );
    }

    #[tokio::test]
    async fn a_damaged_library_is_an_error() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("library.db");
        std::fs::write(&path, "not a database ".repeat(1000)).unwrap();

        let error = open(&path).await.unwrap_err();

        assert_eq!(error.kind(), ErrorKind::Storage);
        assert!(!error.is_from_newer_version());
    }

    #[tokio::test]
    async fn a_newer_library_is_recognized() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("library.db");

        let pool = open(&path).await.unwrap();
        sqlx::query(
            "INSERT INTO _sqlx_migrations (version, description, success, checksum, execution_time)
             VALUES (9999, 'from the future', TRUE, x'00', 0)",
        )
        .execute(&pool)
        .await
        .unwrap();
        pool.close().await;

        assert!(open(&path).await.unwrap_err().is_from_newer_version());
    }
}
