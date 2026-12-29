use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};

use crate::{
    db::open,
    error::Result,
    manga::{ChapterSummary, MangaSummary},
};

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

    pub async fn save_manga(&self, summary: &MangaSummary) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
            r#"
INSERT INTO manga (manga_id, title, description, status) VALUES (?, ?, ?, ?) ON CONFLICT (manga_id) DO UPDATE SET title=excluded.title, description=excluded.description, status=excluded.status
"#,
        ).bind(&summary.id).bind(&summary.title).bind(&summary.description).bind(&summary.status).execute(&mut *tx).await?;

        sqlx::query("DELETE FROM manga_authors WHERE manga_id = ?")
            .bind(&summary.id)
            .execute(&mut *tx)
            .await?;

        for (pos, name) in summary.authors.iter().enumerate() {
            sqlx::query("INSERT INTO manga_authors (manga_id, position, name) VALUES (?, ?, ?)")
                .bind(&summary.id)
                .bind(pos as i64)
                .bind(name)
                .execute(&mut *tx)
                .await?;
        }

        tx.commit().await?;

        Ok(())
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

    pub async fn save_chapter(
        &self,
        manga_id: &str,
        chapter: &ChapterSummary,
        saved_chapter: &SavedChapter,
    ) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query("DELETE FROM downloads WHERE chapter_id = ?")
            .bind(&chapter.id)
            .execute(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO downloads (chapter_id, manga_id, hash, language, volume, chapter_number, title) VALUES (?, ?, ?, ?, ?, ?, ?)")
            .bind(&chapter.id)
            .bind(manga_id)
            .bind(&saved_chapter.hash)
            .bind(&chapter.language)
            .bind(&chapter.volume)
            .bind(&chapter.chapter_number)
            .bind(&chapter.title)
            .execute(&mut *tx)
            .await?;

        for (pos, filename) in saved_chapter.pages.iter().enumerate() {
            sqlx::query(
                "INSERT INTO download_pages (chapter_id, position, filename) VALUES (?,?,?)",
            )
            .bind(&chapter.id)
            .bind(pos as i64)
            .bind(filename)
            .execute(&mut *tx)
            .await?;
        }

        for (pos, name) in chapter.groups.iter().enumerate() {
            sqlx::query("INSERT INTO download_groups (chapter_id, position, name) VALUES (?,?,?)")
                .bind(&chapter.id)
                .bind(pos as i64)
                .bind(name)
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

    fn manga(title: &str, authors: &[&str]) -> MangaSummary {
        MangaSummary {
            id: String::from("manga-1"),
            title: String::from(title),
            description: Some(String::from("A description")),
            status: String::from("ongoing"),
            authors: authors.iter().map(|name| name.to_string()).collect(),
        }
    }

    // Every field is different, so two of them being swapped would show.
    fn chapter(groups: &[&str]) -> ChapterSummary {
        ChapterSummary {
            id: String::from("chapter-1"),
            volume: Some(String::from("2")),
            chapter_number: Some(String::from("12.5")),
            title: Some(String::from("A title")),
            page_count: 3,
            language: String::from("en"),
            groups: groups.iter().map(|name| name.to_string()).collect(),
            external_url: None,
            readable: true,
        }
    }

    // Creates an empty file for each page too, since `load_chapter`
    // checks that they exist.
    fn saved_with_files(library: &Library, pages: &[&str]) -> SavedChapter {
        let folder = library.get_chapter_folder("chapter-1");
        std::fs::create_dir_all(&folder).unwrap();

        for page in pages {
            std::fs::write(folder.join(page), b"").unwrap();
        }

        SavedChapter {
            hash: String::from("abc"),
            pages: pages.iter().map(|page| page.to_string()).collect(),
        }
    }

    async fn names(library: &Library, sql: &'static str) -> Vec<String> {
        sqlx::query_scalar(sql)
            .fetch_all(&library.pool)
            .await
            .unwrap()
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
        let saved = saved_with_files(&library, &["001.png", "002.png"]);

        library.save_manga(&manga("Manga", &[])).await.unwrap();
        library
            .save_chapter("manga-1", &chapter(&[]), &saved)
            .await
            .unwrap();

        let loaded = library.load_chapter("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.hash, "abc");
        assert_eq!(loaded.pages, ["001.png", "002.png"]);
    }

    #[tokio::test]
    async fn chapter_details_go_in_the_right_columns() {
        let (_dir, library) = test_library().await;
        let saved = saved_with_files(&library, &["001.png"]);

        library.save_manga(&manga("Manga", &[])).await.unwrap();
        library
            .save_chapter("manga-1", &chapter(&[]), &saved)
            .await
            .unwrap();

        let row: (String, String, String, String, String, String) = sqlx::query_as(
            "SELECT manga_id, hash, language, volume, chapter_number, title FROM downloads",
        )
        .fetch_one(&library.pool)
        .await
        .unwrap();

        let expected = ["manga-1", "abc", "en", "2", "12.5", "A title"];
        assert_eq!([row.0, row.1, row.2, row.3, row.4, row.5], expected);
    }

    #[tokio::test]
    async fn saving_a_chapter_again_replaces_its_pages_and_groups() {
        let (_dir, library) = test_library().await;
        let long = saved_with_files(&library, &["001.png", "002.png", "003.png"]);
        let short = saved_with_files(&library, &["001.png"]);

        library.save_manga(&manga("Manga", &[])).await.unwrap();
        library
            .save_chapter("manga-1", &chapter(&["B", "A"]), &long)
            .await
            .unwrap();
        library
            .save_chapter("manga-1", &chapter(&["C"]), &short)
            .await
            .unwrap();

        // Leftover rows would show up here if the cascade didn't work.
        let loaded = library.load_chapter("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.pages, ["001.png"]);
        let groups = names(
            &library,
            "SELECT name FROM download_groups ORDER BY position",
        )
        .await;
        assert_eq!(groups, ["C"]);
    }

    #[tokio::test]
    async fn chapter_with_a_missing_file_is_not_trusted() {
        let (_dir, library) = test_library().await;
        let saved = saved_with_files(&library, &["001.png", "002.png"]);
        library.save_manga(&manga("Manga", &[])).await.unwrap();
        library
            .save_chapter("manga-1", &chapter(&[]), &saved)
            .await
            .unwrap();

        std::fs::remove_file(library.get_chapter_folder("chapter-1").join("002.png")).unwrap();

        assert!(library.load_chapter("chapter-1").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn chapter_needs_its_manga_saved_first() {
        let (_dir, library) = test_library().await;
        let saved = saved_with_files(&library, &["001.png"]);

        let result = library.save_chapter("manga-1", &chapter(&[]), &saved).await;

        assert!(result.is_err());
    }

    // Deleting the manga instead of updating it would lose the chapter.
    #[tokio::test]
    async fn updating_a_manga_keeps_its_chapters() {
        let (_dir, library) = test_library().await;
        let saved = saved_with_files(&library, &["001.png"]);

        library
            .save_manga(&manga("Old", &["B", "A"]))
            .await
            .unwrap();
        library
            .save_chapter("manga-1", &chapter(&[]), &saved)
            .await
            .unwrap();
        library.save_manga(&manga("New", &["C"])).await.unwrap();

        assert!(library.load_chapter("chapter-1").await.unwrap().is_some());
        assert_eq!(names(&library, "SELECT title FROM manga").await, ["New"]);
        assert_eq!(
            names(&library, "SELECT name FROM manga_authors").await,
            ["C"]
        );
    }
}
