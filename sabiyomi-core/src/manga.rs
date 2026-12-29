use serde::Serialize;


#[derive(Debug, Serialize)]
pub struct MangaSummary {
    pub id: String,
    pub title: String,
}
