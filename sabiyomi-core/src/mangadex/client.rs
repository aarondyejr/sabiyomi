use std::time::Duration;

use reqwest::Client;
use url::Url;

use crate::{
    error::Result,
    manga::{ChapterSummary, MangaSummary},
    mangadex::responses::{
        ChapterResponse, FeedResponse, ReportPayload, SearchResponse, SingleMangaResponse,
    },
};

pub struct FetchedPage {
    pub bytes: Vec<u8>,
    pub cached: bool,
}

#[derive(Clone)]
pub struct Core {
    pub client: Client,
    pub base_url: String,
    pub report_url: String,
    /// Where cover images are.
    pub uploads_url: String,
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
            uploads_url: String::from("https://uploads.mangadex.org"),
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

    pub async fn fetch_page(&self, url: &str) -> Result<FetchedPage> {
        let response = self.client.get(url).send().await?.error_for_status()?;

        // Read this first, because `bytes()` uses up the response.
        let cached = response
            .headers()
            .get("X-Cache")
            .is_some_and(|value| value.as_bytes().starts_with(b"HIT"));
        let bytes = response.bytes().await?.to_vec();

        Ok(FetchedPage { bytes, cached })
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
            .query(&[
                ("title", title),
                ("limit", &limit.to_string()),
                ("includes[]", "author"),
                ("includes[]", "cover_art"),
                ("order[relevance]", "desc"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<SearchResponse>()
            .await?;

        Ok(results.into_summaries(preferred_lang))
    }

    pub async fn fetch_manga(
        &self,
        manga_id: &str,
        preferred_lang: Option<&str>,
    ) -> Result<MangaSummary> {
        let result = self
            .client
            .get(format!("{}/manga/{}", self.base_url, manga_id))
            .query(&[("includes[]", "author"), ("includes[]", "cover_art")])
            .send()
            .await?
            .error_for_status()?
            .json::<SingleMangaResponse>()
            .await?;

        Ok(result.data.into_summary(preferred_lang))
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
    use serde_json::json;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{path, query_param},
    };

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

    // These fake servers only answer when the query is exactly right,
    // so a misspelled name turns into a 404.
    #[tokio::test]
    async fn search_asks_for_the_best_matches_with_authors_and_covers() {
        let api = MockServer::start().await;
        Mock::given(path("/manga"))
            .and(query_param("title", "Spice & Wolf"))
            .and(query_param("order[relevance]", "desc"))
            .and(query_param("includes[]", "author"))
            .and(query_param("includes[]", "cover_art"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "data": [] })))
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        assert!(core.search_manga("Spice & Wolf", None, None).await.is_ok());
    }

    #[tokio::test]
    async fn fetches_one_manga_by_its_id() {
        let api = MockServer::start().await;
        Mock::given(path("/manga/manga-1"))
            .and(query_param("includes[]", "author"))
            .and(query_param("includes[]", "cover_art"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": {
                    "id": "manga-1",
                    "attributes": {
                        "title": { "en": "Spice and Wolf" },
                        "altTitles": [],
                        "description": { "en": "A merchant meets a wolf." },
                        "status": "completed",
                    },
                    "relationships": [
                        { "type": "author", "attributes": { "name": "Hasekura Isuna" } },
                        { "type": "cover_art", "attributes": { "fileName": "cover.jpg" } },
                    ],
                }
            })))
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        let manga = core.fetch_manga("manga-1", None).await.unwrap();

        assert_eq!(manga.id, "manga-1");
        assert_eq!(manga.title, "Spice and Wolf");
        assert_eq!(manga.status, "completed");
        assert_eq!(manga.authors, ["Hasekura Isuna"]);
        assert_eq!(manga.cover.as_deref(), Some("cover.jpg"));
    }

    #[tokio::test]
    async fn fetching_an_unknown_manga_is_an_error() {
        // Answers everything with a 404.
        let api = MockServer::start().await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        assert!(core.fetch_manga("manga-1", None).await.is_err());
    }

    #[tokio::test]
    async fn chapter_list_asks_for_groups_in_order() {
        let api = MockServer::start().await;
        Mock::given(path("/manga/manga-1/feed"))
            .and(query_param("translatedLanguage[]", "en"))
            .and(query_param("order[chapter]", "asc"))
            .and(query_param("includes[]", "scanlation_group"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": [], "total": 0 })),
            )
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        assert!(core.fetch_chapters("manga-1", "en", None).await.is_ok());
    }
}
