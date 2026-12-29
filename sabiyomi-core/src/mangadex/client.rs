use std::time::Duration;

use reqwest::Client;
use url::Url;

use crate::{
    error::Result,
    manga::{ChapterSummary, MangaSummary},
    mangadex::responses::{ChapterResponse, FeedResponse, ReportPayload, SearchResponse},
};

pub struct Core {
    pub client: Client,
    pub base_url: String,
    pub report_url: String,
}

impl Core {
    pub fn new() -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent("sabiyomi/0.1.0")
            .build()?;

        Ok(Self {
            client,
            base_url: String::from("https://api.mangadex.org"),
            report_url: String::from("https://api.mangadex.network"),
        })
    }

    pub async fn fetch_chapter(&self, chapter_id: &str) -> Result<ChapterResponse> {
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

    pub async fn search_manga(
        &self,
        title: &str,
        preferred_lang: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<MangaSummary>> {
        let limit = limit.unwrap_or(5);

        let results = self
            .client
            .get(format!("{}/manga", self.base_url))
            .query(&[("title", title), ("limit", &limit.to_string())])
            .send()
            .await?
            .error_for_status()?
            .json::<SearchResponse>()
            .await?;

        Ok(results.into_summaries(preferred_lang))
    }

    pub async fn fetch_chapters(
        &self,
        manga_id: &str,
        lang: &str,
        limit: Option<u32>,
    ) -> Result<Vec<ChapterSummary>> {
        let limit = limit.unwrap_or(500);

        let results = self
            .client
            .get(format!("{}/manga/{}/feed", self.base_url, manga_id))
            .query(&[
                ("translatedLanguage[]", lang),
                ("limit", &limit.to_string()),
                ("order[chapter]", "asc"),
                ("includes[]", "scanlation_group"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<FeedResponse>()
            .await?;

        Ok(results.into_summaries())
    }

    pub async fn report_server(&self, report: ReportPayload) -> Result<()> {
        if is_mangadex(&report.url) {
            return Ok(());
        }

        self.client
            .post(format!("{}/report", self.report_url))
            .json(&report)
            .send()
            .await?
            .error_for_status()?;

        Ok(())
    }
}

fn is_mangadex(url: &str) -> bool {
    Url::parse(url).is_ok_and(|url| {
        url.host_str()
            .is_some_and(|host| host == "mangadex.org" || host.ends_with(".mangadex.org"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_mangadex_and_its_subdomains() {
        assert!(is_mangadex("https://mangadex.org/"));
        assert!(is_mangadex("https://uploads.mangadex.org/data/x.png"));
    }

    #[test]
    fn rejects_other_hosts() {
        assert!(!is_mangadex("https://abc.mangadex.network/data/x.png"));
        assert!(!is_mangadex("https://notmangadex.org/x.png"));
    }
}
