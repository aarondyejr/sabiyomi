use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::{error::Result, mangadex::download::write_atomic};

pub struct Cache {
    download_folder: PathBuf,
}

#[derive(Serialize, Deserialize, Debug)]
pub struct SavedChapter {
    pub hash: String,
    pub pages: Vec<String>,
}

impl Cache {
    pub fn new(download_folder: PathBuf) -> Self {
        Self { download_folder }
    }

    pub fn update_download_folder(&mut self, new_folder: PathBuf) {
        self.download_folder = new_folder;
    }

    pub fn get_chapter_folder(&self, chapter_id: &str) -> PathBuf {
        self.download_folder.join(chapter_id)
    }

    pub async fn load(&self, chapter_id: &str) -> Result<Option<SavedChapter>> {
        let chapter_folder = self.get_chapter_folder(chapter_id);

        let contents = match tokio::fs::read(chapter_folder.join("chapter.json")).await {
            Ok(contents) => contents,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => Err(e)?,
        };

        let chapter = match serde_json::from_slice::<SavedChapter>(&contents) {
            Ok(saved_chapter) => saved_chapter,
            Err(_) => return Ok(None),
        };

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
        let chapter_folder = self.get_chapter_folder(chapter_id);

        let chapter_json = chapter_folder.join("chapter.json");

        let bytes = serde_json::to_vec(&saved_chapter)?;

        write_atomic(&bytes, &chapter_json).await
    }
}
