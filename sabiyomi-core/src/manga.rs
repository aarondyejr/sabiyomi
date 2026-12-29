use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MangaSummary {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub status: String,
    pub authors: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterSummary {
    pub id: String,
    pub title: Option<String>,
    pub volume: Option<String>,
    pub chapter_number: Option<String>,
    pub page_count: u32,
    pub readable: bool,
    pub external_url: Option<String>,
    pub groups: Vec<String>,
    pub language: String,
}
