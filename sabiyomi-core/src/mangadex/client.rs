use crate::error::Result;
use reqwest::Client;

use crate::mangadex::responses::ChapterResponse;

pub struct Core {
    pub client: Client,
    pub base_url: String,
}

impl Core {
    pub fn new() -> Result<Self> {
        let client = Client::builder().user_agent("sabiyomi/0.1.0").build()?;

        Ok(Self {
            client,
            base_url: String::from("https://api.mangadex.org"),
        })
    }

    pub async fn fetch_chapter(&self, chapter_id: String) -> Result<ChapterResponse> {
        Ok(self
            .client
            .get(format!("{}/at-home/server/{}", self.base_url, chapter_id).as_str())
            .send()
            .await?
            .error_for_status()?
            .json::<ChapterResponse>()
            .await?)
    }

    pub async fn fetch_page(&self, url: &str) -> Result<Vec<u8>> {
        Ok(self
            .client
            .get(url)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?
            .to_vec())
    }
}
