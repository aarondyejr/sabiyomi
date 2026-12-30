use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Serialize, Deserialize, FromRow)]
pub struct MangaSummary {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    /// The cover's filename on MangaDex.
    pub cover: Option<String>,
    #[sqlx(skip)]
    pub authors: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ChapterSummary {
    pub id: String,
    pub title: Option<String>,
    pub volume: Option<String>,
    pub chapter_number: Option<String>,
    pub page_count: u32,
    #[sqlx(skip)]
    pub readable: bool,
    #[sqlx(skip)]
    pub external_url: Option<String>,
    #[sqlx(skip)]
    pub groups: Vec<String>,
    pub language: String,
}
