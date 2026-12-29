use std::path::PathBuf;

use sqlx::SqlitePool;

use crate::{db::open, error::Result};

pub struct Library {
    pool: SqlitePool,
    download_folder: PathBuf,
}

pub struct SavedChapter {
    pub hash: String,
    pub pages: Vec<String>,
}

impl Library {
    pub async fn new(path: PathBuf) -> Result<Self> {
        Ok(Self {
            pool: open(&path.join("library.db")).await?,
            download_folder: path.join("downloads"),
        })
    }

    pub fn update_download_folder(&mut self, new_folder: PathBuf) {
        self.download_folder = new_folder;
    }

    pub fn get_chapter_folder(&self, chapter_id: &str) -> PathBuf {
        self.download_folder.join(chapter_id)
    }

    pub async fn load(&self, chapter_id: &str) -> Result<Option<SavedChapter>> {
        let chapter_folder = self.get_chapter_folder(chapter_id);

        let hash: Option<String> =
            sqlx::query_scalar("SELECT hash FROM downloads WHERE chapter_id = ?")
                .bind(chapter_id)
                .fetch_optional(&self.pool)
                .await?;

        let Some(hash) = hash else {
            return Ok(None);
        };

        let pages: Vec<String> = sqlx::query_scalar(
            "SELECT filename FROM download_pages WHERE chapter_id = ? ORDER BY position",
        )
        .bind(chapter_id)
        .fetch_all(&self.pool)
        .await?;

        let chapter: SavedChapter = SavedChapter { hash, pages };

        if !chapter
            .pages
            .iter()
            .all(|p| chapter_folder.join(p).is_file())
        {
            return Ok(None);
        }

        Ok(Some(chapter))
    }

    pub async fn save(&self, chapter_id: &str, saved_chapter: &SavedChapter) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query("DELETE FROM downloads WHERE chapter_id = ?")
            .bind(chapter_id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO downloads (chapter_id, hash) VALUES (?,?)")
            .bind(chapter_id)
            .bind(&saved_chapter.hash)
            .execute(&mut *tx)
            .await?;

        for (pos, filename) in saved_chapter.pages.iter().enumerate() {
            sqlx::query(
                "INSERT INTO download_pages (chapter_id, position, filename) VALUES (?,?,?)",
            )
            .bind(chapter_id)
            .bind(pos as i64)
            .bind(filename)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;

        Ok(())
    }
}
