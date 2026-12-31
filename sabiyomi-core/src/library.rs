use std::{collections::HashMap, path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};
use sqlx::{FromRow, SqlitePool};
use tokio::sync::Mutex;

use crate::{
    db::open,
    error::Result,
    manga::{ChapterSummary, MangaSummary},
};

pub struct Library {
    pool: SqlitePool,
    download_folder: PathBuf,
    cover_folder: PathBuf,
    chapter_locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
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

/// The chapter you read most recently in a manga, and how far you got.
#[derive(Debug, PartialEq, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastRead {
    pub manga_id: String,
    pub chapter_number: Option<String>,
    pub chapter_id: String,
    pub page: i64,
    pub total: i64,
}

impl Library {
    pub async fn new(path: PathBuf) -> Result<Self> {
        Ok(Self {
            pool: open(&path.join("library.db")).await?,
            download_folder: path.join("downloads"),
            cover_folder: path.join("covers"),
            chapter_locks: Default::default(),
        })
    }

    pub async fn chapter_lock(&self, chapter_id: String) -> Arc<Mutex<()>> {
        self.chapter_locks
            .lock()
            .await
            .entry(chapter_id)
            .or_default()
            .clone()
    }

    pub fn update_download_folder(&mut self, new_folder: PathBuf) {
        self.download_folder = new_folder;
    }

    pub fn get_chapter_folder(&self, chapter_id: &str) -> PathBuf {
        self.download_folder.join(chapter_id)
    }

    /// Where a manga's cover goes, whether or not it's there yet.
    pub fn get_cover_path(&self, manga_id: &str, filename: &str) -> PathBuf {
        self.cover_folder.join(manga_id).join(filename)
    }

    pub async fn save_manga(&self, summary: &MangaSummary) -> Result<()> {
        let mut tx = self.pool.begin().await?;

        sqlx::query(
      r#"
INSERT INTO manga (manga_id, title, description, status, cover) VALUES (?, ?, ?, ?, ?) ON CONFLICT (manga_id) DO UPDATE SET title=excluded.title, description=excluded.description, status=excluded.status, cover=excluded.cover
"#,
    ).bind(&summary.id).bind(&summary.title).bind(&summary.description).bind(&summary.status).bind(&summary.cover).execute(&mut *tx).await?;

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
    pub async fn list_chapters(&self, manga_id: &str) -> Result<Vec<ChapterSummary>> {
        let mut chapters = sqlx::query_as::<_, ChapterSummary>(
            "
        SELECT
            chapter_id AS id,
            title,
            volume,
            chapter_number,
            language,
            (
                SELECT COUNT(*)
                FROM download_pages
                WHERE download_pages.chapter_id = downloads.chapter_id
            ) AS page_count
        FROM downloads
        WHERE manga_id = ?
        ORDER BY CAST(chapter_number AS REAL), CAST(volume AS REAL)
        ",
        )
        .bind(manga_id)
        .fetch_all(&self.pool)
        .await?;

        for chapter in &mut chapters {
            chapter.groups = sqlx::query_scalar(
                "SELECT name FROM download_groups WHERE chapter_id = ? ORDER BY position",
            )
            .bind(&chapter.id)
            .fetch_all(&self.pool)
            .await?;

            // It's on disk, so it can always be read.
            chapter.readable = true;
        }

        Ok(chapters)
    }

    pub async fn list_manga(&self) -> Result<Vec<MangaSummary>> {
        let mut mangas = sqlx::query_as::<_, MangaSummary>(
            r#"SELECT manga_id AS id, title, description, status, cover
FROM manga
WHERE EXISTS (SELECT 1 FROM downloads WHERE downloads.manga_id = manga.manga_id)
ORDER BY title COLLATE NOCASE"#,
        )
        .fetch_all(&self.pool)
        .await?;

        for manga in &mut mangas {
            manga.authors = sqlx::query_scalar(
                "SELECT name FROM manga_authors WHERE manga_id = ? ORDER BY position ASC",
            )
            .bind(&manga.id)
            .fetch_all(&self.pool)
            .await?;
        }

        Ok(mangas)
    }

    pub async fn load_manga(&self, manga_id: &str) -> Result<Option<MangaSummary>> {
        let mut manga = sqlx::query_as::<_, MangaSummary>(
            "SELECT manga_id AS id, title, description, status, cover
         FROM manga WHERE manga_id = ?",
        )
        .bind(manga_id)
        .fetch_optional(&self.pool)
        .await?;

        if let Some(ref mut m) = manga {
            m.authors = sqlx::query_scalar(
                "SELECT name FROM manga_authors WHERE manga_id = ? ORDER BY position ASC",
            )
            .bind(&m.id)
            .fetch_all(&self.pool)
            .await?;
        }

        Ok(manga)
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

    pub async fn save_progress(
        &self,
        chapter_id: &str,
        progress: &ReadProgress,
        manga_id: &str,
        chapter_number: Option<&str>,
    ) -> Result<()> {
        sqlx::query(
      r#"
INSERT INTO progress (chapter_id, page, total, manga_id, chapter_number, read_at)
VALUES (?, ?, ?, ?, ?, CAST(unixepoch('subsec') * 1000 AS INTEGER))
ON CONFLICT (chapter_id) DO UPDATE SET page=excluded.page, total=excluded.total, manga_id=excluded.manga_id, chapter_number=excluded.chapter_number, read_at=excluded.read_at"#,
    ).bind(chapter_id).bind(progress.page).bind(progress.total).bind(manga_id).bind(chapter_number).execute(&self.pool).await?;

        Ok(())
    }

    /// Progress for several chapters at once, by chapter ID. Leaves out any
    /// that were never read.
    pub async fn list_progress(
        &self,
        chapter_ids: &[String],
    ) -> Result<HashMap<String, ReadProgress>> {
        // Sent as one JSON list, because SQLite can't take a list of values.
        let rows: Vec<(String, i64, i64)> = sqlx::query_as(
            r#"
SELECT chapter_id, page, total
FROM progress
WHERE chapter_id IN (SELECT value FROM json_each(?))"#,
        )
        .bind(serde_json::to_string(chapter_ids)?)
        .fetch_all(&self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|(id, page, total)| (id, ReadProgress { page, total }))
            .collect())
    }

    /// One per manga in the library, leaving out any you haven't started.
    pub async fn list_last_read(&self) -> Result<Vec<LastRead>> {
        // Numbers each manga's chapters from the most recently read, then keeps
        // number 1. Without a `read_at`, the furthest chapter is the best guess.
        Ok(sqlx::query_as::<_, LastRead>(
            r#"
SELECT manga_id, chapter_number, chapter_id, page, total
FROM (
    SELECT progress.manga_id, progress.chapter_number, progress.chapter_id, progress.page, progress.total,
        ROW_NUMBER() OVER (
            PARTITION BY manga_id
            ORDER BY progress.read_at DESC, CAST(chapter_number AS REAL) DESC
        ) AS recency
    FROM progress
    WHERE manga_id IS NOT NULL AND manga_id != ''
)
WHERE recency = 1"#,
        )
        .fetch_all(&self.pool)
        .await?)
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
            cover: Some(String::from("cover.jpg")),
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
        library
            .save_progress("chapter-1", &saved, "manga-1", Some("12.5"))
            .await
            .unwrap();

        let loaded = library.load_progress("chapter-1").await.unwrap().unwrap();
        assert_eq!(loaded.page, 3);
        assert_eq!(loaded.total, 20);
    }

    #[tokio::test]
    async fn saving_progress_again_replaces_it() {
        let (_dir, library) = test_library().await;

        let first = ReadProgress { page: 3, total: 20 };
        let second = ReadProgress { page: 7, total: 21 };
        library
            .save_progress("chapter-1", &first, "manga-1", Some("12.5"))
            .await
            .unwrap();
        library
            .save_progress("chapter-1", &second, "manga-1", Some("12.5"))
            .await
            .unwrap();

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

    // Three manga, because most mistakes here only show with several.
    #[tokio::test]
    async fn loads_one_manga_by_its_id() {
        let (_dir, library) = test_library().await;

        let mut other = manga("Another manga", &["Someone else"]);
        other.id = String::from("manga-2");
        library.save_manga(&other).await.unwrap();
        library
            .save_manga(&manga("A manga", &["Writer", "Artist"]))
            .await
            .unwrap();

        let loaded = library.load_manga("manga-1").await.unwrap().unwrap();

        assert_eq!(loaded.id, "manga-1");
        assert_eq!(loaded.title, "A manga");
        assert_eq!(loaded.description.as_deref(), Some("A description"));
        assert_eq!(loaded.status, "ongoing");
        assert_eq!(loaded.cover.as_deref(), Some("cover.jpg"));
        assert_eq!(loaded.authors, ["Writer", "Artist"]);
    }

    #[tokio::test]
    async fn loading_an_unknown_manga_finds_nothing() {
        let (_dir, library) = test_library().await;

        assert!(library.load_manga("manga-1").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn lists_manga_with_chapters_in_order() {
        let (_dir, library) = test_library().await;
        let saved = saved_with_files(&library, &["001.png"]);

        // "apple" is lowercase, which sorts after "Banana" by default.
        for (id, title, author) in [("m-1", "Banana", "A"), ("m-2", "apple", "B")] {
            let mut manga = manga(title, &[author]);
            manga.id = String::from(id);
            library.save_manga(&manga).await.unwrap();

            let mut chapter = chapter(&[]);
            chapter.id = format!("chapter-of-{id}");
            library.save_chapter(id, &chapter, &saved).await.unwrap();
        }

        // Saved, but nothing downloaded, so it shouldn't be listed.
        library.save_manga(&manga("Empty", &["C"])).await.unwrap();

        let listed = library.list_manga().await.unwrap();

        let titles: Vec<_> = listed.iter().map(|manga| &manga.title).collect();
        assert_eq!(titles, ["apple", "Banana"]);
        assert_eq!(listed[0].id, "m-2");
        assert_eq!(listed[0].authors, ["B"]);
        assert_eq!(listed[1].authors, ["A"]);
        assert_eq!(listed[0].cover.as_deref(), Some("cover.jpg"));
        assert_eq!(listed[0].status, "ongoing");
    }

    #[tokio::test]
    async fn lists_progress_for_just_the_chapters_asked_for() {
        let (_dir, library) = test_library().await;
        for (id, page) in [("a", 1), ("b", 2), ("other", 3)] {
            read(&library, id, page).await;
        }

        let asked = ["a", "b", "never-read"].map(String::from);
        let progress = library.list_progress(&asked).await.unwrap();

        assert_eq!(progress.len(), 2);
        assert_eq!(progress["a"].page, 1);
        assert_eq!(progress["b"].page, 2);
        assert_eq!(progress["b"].total, 20);
        assert!(library.list_progress(&[]).await.unwrap().is_empty());
    }

    // Downloads chapters `numbers` of a manga, with IDs like "m-1-12".
    async fn download(library: &Library, manga_id: &str, numbers: &[&str]) {
        let mut manga = manga("Manga", &[]);
        manga.id = String::from(manga_id);
        library.save_manga(&manga).await.unwrap();

        let saved = saved_with_files(library, &["001.png"]);
        for number in numbers {
            let mut chapter = chapter(&["A"]);
            chapter.id = format!("{manga_id}-{number}");
            chapter.chapter_number = Some(number.to_string());
            library
                .save_chapter(manga_id, &chapter, &saved)
                .await
                .unwrap();
        }
    }

    // Takes the manga and number from IDs like "m-1-12". Without a dash, it's a
    // oneshot.
    async fn read(library: &Library, chapter_id: &str, page: i64) {
        let (manga_id, number) = match chapter_id.rsplit_once('-') {
            Some((manga_id, number)) => (manga_id, Some(number)),
            None => (chapter_id, None),
        };

        // The clock only counts milliseconds, so make sure one goes by.
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        library
            .save_progress(
                chapter_id,
                &ReadProgress { page, total: 20 },
                manga_id,
                number,
            )
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn last_read_is_the_latest_chapter_of_each_manga() {
        let (_dir, library) = test_library().await;
        download(&library, "m-1", &["1", "2", "10"]).await;
        download(&library, "m-2", &["5"]).await;
        download(&library, "never-opened", &["1"]).await;

        read(&library, "m-1-10", 3).await;
        read(&library, "m-1-1", 19).await;
        read(&library, "m-2-5", 7).await;
        // Going back to an earlier chapter counts, even though 10 is further.
        read(&library, "m-1-2", 4).await;
        // Still downloading, so it isn't in `downloads` yet.
        read(&library, "m-3-1", 2).await;
        read(&library, "oneshot", 1).await;

        let mut last_read = library.list_last_read().await.unwrap();
        last_read.sort_by(|a, b| a.manga_id.cmp(&b.manga_id));

        let expected = [
            ("m-1", "m-1-2", Some("2"), 4),
            ("m-2", "m-2-5", Some("5"), 7),
            ("m-3", "m-3-1", Some("1"), 2),
            ("oneshot", "oneshot", None, 1),
        ]
        .map(|(manga, chapter, number, page)| LastRead {
            manga_id: String::from(manga),
            chapter_number: number.map(String::from),
            chapter_id: String::from(chapter),
            page,
            total: 20,
        });
        assert_eq!(last_read, expected);
    }

    #[tokio::test]
    async fn old_progress_without_a_manga_is_skipped_until_its_read_again() {
        let (_dir, library) = test_library().await;
        for id in ["m-1-1", "m-2-1"] {
            read(&library, id, 1).await;
        }
        sqlx::query("UPDATE progress SET manga_id = NULL, chapter_number = NULL")
            .execute(&library.pool)
            .await
            .unwrap();

        assert!(library.list_last_read().await.unwrap().is_empty());

        read(&library, "m-1-1", 2).await;
        let last_read = library.list_last_read().await.unwrap();
        assert_eq!(last_read.len(), 1);
        assert_eq!(last_read[0].manga_id, "m-1");
        assert_eq!(last_read[0].chapter_number.as_deref(), Some("1"));
    }

    #[tokio::test]
    async fn progress_from_before_read_at_uses_the_furthest_chapter() {
        let (_dir, library) = test_library().await;
        download(&library, "m-1", &["9", "10", "2"]).await;
        for number in ["9", "10", "2"] {
            read(&library, &format!("m-1-{number}"), 1).await;
        }
        sqlx::query("UPDATE progress SET read_at = NULL")
            .execute(&library.pool)
            .await
            .unwrap();

        let last_read = library.list_last_read().await.unwrap();
        assert_eq!(last_read[0].chapter_id, "m-1-10");

        // Anything read since then comes first.
        read(&library, "m-1-2", 5).await;
        let last_read = library.list_last_read().await.unwrap();
        assert_eq!(last_read[0].chapter_id, "m-1-2");
    }

    #[tokio::test]
    async fn lists_one_mangas_chapters_in_order() {
        let (_dir, library) = test_library().await;
        let one_page = saved_with_files(&library, &["001.png"]);
        let two_pages = saved_with_files(&library, &["001.png", "002.png"]);

        for id in ["m-1", "m-2"] {
            let mut manga = manga("Manga", &[]);
            manga.id = String::from(id);
            library.save_manga(&manga).await.unwrap();
        }

        // As text, "10" and "18.1" would come before "2".
        for (manga_id, number, group, saved) in [
            ("m-1", "18.1", "A", &one_page),
            ("m-1", "2", "B", &two_pages),
            ("m-1", "10", "C", &one_page),
            ("m-2", "5", "D", &one_page),
        ] {
            let mut chapter = chapter(&[group]);
            chapter.id = format!("{manga_id}-{number}");
            chapter.chapter_number = Some(String::from(number));
            library
                .save_chapter(manga_id, &chapter, saved)
                .await
                .unwrap();
        }

        let listed = library.list_chapters("m-1").await.unwrap();

        let ids: Vec<_> = listed.iter().map(|chapter| &chapter.id).collect();
        assert_eq!(ids, ["m-1-2", "m-1-10", "m-1-18.1"]);

        let first = &listed[0];
        assert_eq!(first.page_count, 2);
        assert_eq!(first.groups, ["B"]);
        assert_eq!(first.volume.as_deref(), Some("2"));
        assert_eq!(first.chapter_number.as_deref(), Some("2"));
        assert_eq!(first.title.as_deref(), Some("A title"));
        assert_eq!(first.language, "en");
        assert!(first.readable);
        assert_eq!(listed[1].page_count, 1);
    }
}
