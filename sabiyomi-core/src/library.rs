use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::{db::open, error::Result};

pub struct Library {
    pool: SqlitePool,
    download_folder: PathBuf,
}

pub struct SavedChapter {
    pub hash: String,
    pub pages: Vec<String>,
}

#[derive(Debug, FromRow, Serialize, Deserialize)]
pub struct ReadProgress {
    pub page: i64,
    pub total: i64,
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

    pub async fn load_chapter(&self, chapter_id: &str) -> Result<Option<SavedChapter>> {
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

    pub async fn save_chapter(&self, chapter_id: &str, saved_chapter: &SavedChapter) -> Result<()> {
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

    pub async fn load_progress(&self, chapter_id: &str) -> Result<Option<ReadProgress>> {
        Ok(
            sqlx::query_as::<_, ReadProgress>("SELECT * FROM progress WHERE chapter_id = ?")
                .bind(chapter_id)
                .fetch_optional(&self.pool)
                .await?,
        )
    }

    pub async fn save_progress(&self, chapter_id: &str, progress: &ReadProgress) -> Result<()> {
        sqlx::query(
            r#"
INSERT INTO progress (chapter_id, page, total) VALUES (?,?,?) ON CONFLICT (chapter_id) DO UPDATE SET page=excluded.page, total=excluded.total"#,
        ).bind(chapter_id).bind(progress.page).bind(progress.total).execute(&self.pool).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use tempfile::{TempDir, tempdir};

    use super::*;

    // A brand-new library in its own temporary folder. Keep the TempDir
    // around: the folder is deleted as soon as it goes away.
    async fn test_library() -> (TempDir, Library) {
        let dir = tempdir().unwrap();
        let library = Library::new(dir.path().to_path_buf()).await.unwrap();

        (dir, library)
    }

    // Builds a chapter and creates an empty file for each page,
    // since `load` checks that the files exist.
    fn chapter_with_files(library: &Library, chapter_id: &str, pages: &[&str]) -> SavedChapter {
        let folder = library.get_chapter_folder(chapter_id);
        std::fs::create_dir_all(&folder).unwrap();

        for page in pages {
            std::fs::write(folder.join(page), b"").unwrap();
        }

        SavedChapter {
            hash: String::from("abc"),
            pages: pages.iter().map(|page| page.to_string()).collect(),
        }
    }

    #[tokio::test]
    async fn unread_chapter_has_no_progress() {
        let (_dir, library) = test_library().await;

        let progress = library.load_progress("chapter-1").await.unwrap();

        assert!(progress.is_none());
    }

    #[tokio::test]
    async fn progress_survives_a_save_and_load() {
        let (_dir, library) = test_library().await;

        // Different numbers, so swapping page and total would fail.
        let saved = ReadProgress { page: 3, total: 20 };
        library.save_progress("chapter-1", &saved).await.unwrap();

        let loaded = library.load_progress("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.page, 3);
        assert_eq!(loaded.total, 20);
    }

    #[tokio::test]
    async fn saving_progress_again_replaces_it() {
        let (_dir, library) = test_library().await;

        let first = ReadProgress { page: 3, total: 20 };
        let second = ReadProgress { page: 7, total: 21 };
        library.save_progress("chapter-1", &first).await.unwrap();
        library.save_progress("chapter-1", &second).await.unwrap();

        let loaded = library.load_progress("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.page, 7);
        assert_eq!(loaded.total, 21);
    }

    #[tokio::test]
    async fn chapter_survives_a_save_and_load() {
        let (_dir, library) = test_library().await;
        let chapter = chapter_with_files(&library, "chapter-1", &["001.png", "002.png"]);

        library.save_chapter("chapter-1", &chapter).await.unwrap();

        let loaded = library.load_chapter("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.hash, "abc");
        assert_eq!(loaded.pages, ["001.png", "002.png"]);
    }

    #[tokio::test]
    async fn saving_a_chapter_again_replaces_its_pages() {
        let (_dir, library) = test_library().await;
        let long = chapter_with_files(&library, "chapter-1", &["001.png", "002.png", "003.png"]);
        let short = chapter_with_files(&library, "chapter-1", &["001.png"]);

        library.save_chapter("chapter-1", &long).await.unwrap();
        library.save_chapter("chapter-1", &short).await.unwrap();

        // Leftover rows would show up here if the cascade didn't work.
        let loaded = library.load_chapter("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.pages, ["001.png"]);
    }

    #[tokio::test]
    async fn chapter_with_a_missing_file_is_not_trusted() {
        let (_dir, library) = test_library().await;
        let chapter = chapter_with_files(&library, "chapter-1", &["001.png", "002.png"]);
        library.save_chapter("chapter-1", &chapter).await.unwrap();

        std::fs::remove_file(library.get_chapter_folder("chapter-1").join("002.png")).unwrap();

        assert!(library.load_chapter("chapter-1").await.unwrap().is_none());
    }
}
