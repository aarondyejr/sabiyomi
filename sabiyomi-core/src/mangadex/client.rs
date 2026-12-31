use std::time::Duration;

use reqwest::Client;
use url::Url;

use crate::{
    error::Result,
    manga::{ChapterBatch, ChapterSummary, MangaSummary, SearchResults},
    mangadex::responses::{
        ChapterResponse, FeedResponse, ReportPayload, SearchResponse, SingleMangaResponse,
    },
};

/// The most that MangaDex gives in one request.
const MAX_CHAPTERS: u32 = 500;

pub struct FetchedPage {
    pub bytes: Vec<u8>,
    pub cached: bool,
}

#[derive(Clone)]
pub struct Core {
    pub client: Client,
    pub base_url: String,
    pub report_url: String,
    pub uploads_url: String,
}

impl Core {
    pub fn new() -> Result<Self> {
        let version = env!("CARGO_PKG_VERSION");

        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .user_agent(format!("sabiyomi/{}", version))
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

        // Read first, because `bytes()` uses up the response.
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
        offset: Option<u32>,
    ) -> Result<SearchResults> {
        let limit = limit.unwrap_or(5);
        let offset = offset.unwrap_or(0);

        let results = self
            .client
            .get(format!("{}/manga", self.base_url))
            .query(&[
                ("title", title),
                ("limit", &limit.to_string()),
                ("offset", &offset.to_string()),
                ("includes[]", "author"),
                ("includes[]", "cover_art"),
                ("order[relevance]", "desc"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<SearchResponse>()
            .await?;

        Ok(results.into_results(preferred_lang))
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

    /// Every chapter in one language, or just the first `limit`.
    pub async fn fetch_chapters(
        &self,
        manga_id: &str,
        lang: &str,
        limit: Option<u32>,
    ) -> Result<Vec<ChapterSummary>> {
        let mut chapters = Vec::new();

        loop {
            let offset = chapters.len() as u32;
            let size = limit.map_or(MAX_CHAPTERS, |limit| (limit - offset).min(MAX_CHAPTERS));

            let batch = self
                .fetch_chapter_batch(manga_id, lang, size, offset)
                .await?;

            let wanted = limit.unwrap_or(batch.total).min(batch.total);
            let was_empty = batch.chapters.is_empty();
            chapters.extend(batch.chapters);

            if was_empty || chapters.len() as u32 >= wanted {
                return Ok(chapters);
            }
        }
    }

    /// One part of the list, to show some before the rest has loaded.
    pub async fn fetch_chapter_batch(
        &self,
        manga_id: &str,
        lang: &str,
        limit: u32,
        offset: u32,
    ) -> Result<ChapterBatch> {
        let results = self
            .client
            .get(format!("{}/manga/{}/feed", self.base_url, manga_id))
            .query(&[
                ("translatedLanguage[]", lang),
                ("limit", &limit.min(MAX_CHAPTERS).to_string()),
                ("offset", &offset.to_string()),
                ("order[chapter]", "asc"),
                // Keeps versions of a chapter in the same order between batches.
                ("order[createdAt]", "asc"),
                ("includes[]", "scanlation_group"),
            ])
            .send()
            .await?
            .error_for_status()?
            .json::<FeedResponse>()
            .await?;

        Ok(ChapterBatch {
            total: results.total,
            chapters: results.into_summaries(),
        })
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

    #[tokio::test]
    async fn requests_say_which_version_of_the_app_sent_them() {
        let api = MockServer::start().await;
        Mock::given(path("/page.png"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&api)
            .await;

        let url = format!("{}/page.png", api.uri());
        Core::new().unwrap().fetch_page(&url).await.unwrap();

        let requests = api.received_requests().await.unwrap();
        assert_eq!(
            requests[0].headers["user-agent"],
            concat!("sabiyomi/", env!("CARGO_PKG_VERSION"))
        );
    }

    #[tokio::test]
    async fn search_asks_for_the_best_matches_with_authors_and_covers() {
        let api = MockServer::start().await;
        Mock::given(path("/manga"))
            .and(query_param("title", "Spice & Wolf"))
            .and(query_param("order[relevance]", "desc"))
            .and(query_param("limit", "30"))
            .and(query_param("offset", "60"))
            .and(query_param("includes[]", "author"))
            .and(query_param("includes[]", "cover_art"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "data": [], "total": 62 })),
            )
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        let results = core
            .search_manga("Spice & Wolf", None, Some(30), Some(60))
            .await
            .unwrap();

        assert_eq!(results.total, 62);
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

    fn feed(ids: std::ops::Range<u32>, total: u32) -> ResponseTemplate {
        let data: Vec<_> = ids
            .map(|id| {
                json!({
                    "id": id.to_string(),
                    "attributes": {
                        "volume": null, "chapter": id.to_string(), "title": null, "pages": 1,
                        "translatedLanguage": "en", "externalUrl": null, "isUnavailable": false,
                    },
                    "relationships": [],
                })
            })
            .collect();

        ResponseTemplate::new(200).set_body_json(json!({ "data": data, "total": total }))
    }

    #[tokio::test]
    async fn long_manga_take_several_requests() {
        let api = MockServer::start().await;
        for (offset, ids) in [("0", 0..500), ("500", 500..1000), ("1000", 1000..1003)] {
            Mock::given(path("/manga/manga-1/feed"))
                .and(query_param("limit", "500"))
                .and(query_param("offset", offset))
                .respond_with(feed(ids, 1003))
                .expect(1)
                .mount(&api)
                .await;
        }

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        let chapters = core.fetch_chapters("manga-1", "en", None).await.unwrap();

        assert_eq!(chapters.len(), 1003);
        assert_eq!(chapters[1002].id, "1002");
    }

    #[tokio::test]
    async fn stops_at_the_limit() {
        let api = MockServer::start().await;
        Mock::given(path("/manga/manga-1/feed"))
            .and(query_param("limit", "2"))
            .respond_with(feed(0..2, 1003))
            .expect(1)
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();

        let chapters = core.fetch_chapters("manga-1", "en", Some(2)).await.unwrap();

        assert_eq!(chapters.len(), 2);
    }
}
