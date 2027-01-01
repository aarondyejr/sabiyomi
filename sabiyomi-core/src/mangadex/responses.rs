use std::collections::BTreeMap;

use serde::{Deserialize, Deserializer, Serialize};
use url::Url;

use crate::manga::{ChapterSummary, MangaSummary, SearchResults};

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterResponse {
    pub result: String,
    pub base_url: String,
    pub chapter: ChapterPages,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterPages {
    pub hash: String,
    pub data: Vec<String>,
    pub data_saver: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct ReportPayload {
    pub url: String,
    pub success: bool,
    pub cached: bool,
    pub bytes: i64,
    pub duration: u128,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResponse {
    pub data: Vec<MangaResponse>,
    pub total: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaResponse {
    pub id: String,
    pub attributes: MangaAttributes,
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaAttributes {
    #[serde(deserialize_with = "map_or_empty_list")]
    pub title: BTreeMap<String, String>,
    pub alt_titles: Vec<BTreeMap<String, String>>,
    #[serde(deserialize_with = "map_or_empty_list")]
    pub description: BTreeMap<String, String>,
    pub status: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedResponse {
    pub data: Vec<FeedChapter>,
    pub total: u32,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedChapter {
    pub id: String,
    pub attributes: ChapterAttributes,
    pub relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterAttributes {
    pub volume: Option<String>,
    pub chapter: Option<String>,
    pub title: Option<String>,
    pub pages: u32,
    pub translated_language: String,
    pub external_url: Option<String>,
    pub is_unavailable: bool,
}

#[derive(Debug, Deserialize)]
pub struct Relationship {
    #[serde(rename = "type")]
    pub kind: String,
    // Only filled in for the kinds asked for with `includes[]`.
    pub attributes: Option<RelationshipAttributes>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationshipAttributes {
    pub name: Option<String>,
    pub file_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct SingleMangaResponse {
    pub data: MangaResponse,
}

impl ChapterAttributes {
    pub fn is_readable(&self) -> bool {
        self.external_url.is_none() && !self.is_unavailable
    }

    /// Where to read it instead, if it's still up on another site. Anyone can
    /// upload to MangaDex, so only real web links count.
    pub fn outside_link(&self) -> Option<&str> {
        let link = self.external_url.as_deref()?;
        let url = Url::parse(link).ok()?;
        (!self.is_unavailable && matches!(url.scheme(), "http" | "https")).then_some(link)
    }
}

impl FeedChapter {
    pub fn into_summary(self) -> ChapterSummary {
        let readable = self.attributes.is_readable();
        let external_url = self.attributes.outside_link().map(String::from);
        let groups = self.group_names();
        ChapterSummary {
            id: self.id,
            title: self.attributes.title,
            volume: self.attributes.volume,
            chapter_number: self.attributes.chapter,
            page_count: self.attributes.pages,
            external_url,
            language: self.attributes.translated_language,
            groups,
            readable,
        }
    }

    pub fn group_names(&self) -> Vec<String> {
        self.relationships
            .iter()
            .filter(|r| r.kind == "scanlation_group")
            .filter_map(|r| r.attributes.as_ref()?.name.clone())
            .collect()
    }
}

impl MangaResponse {
    pub fn into_summary(self, preferred_lang: Option<&str>) -> MangaSummary {
        let title = self
            .attributes
            .title(preferred_lang)
            .filter(|t| !t.trim().is_empty())
            .unwrap_or("Untitled")
            .to_string();

        let authors = self.author_names();
        let cover = self.cover_filename();
        let description = self
            .attributes
            .description(preferred_lang)
            .map(String::from);

        MangaSummary {
            id: self.id,
            title,
            status: self.attributes.status,
            description,
            cover,
            authors,
        }
    }

    pub fn author_names(&self) -> Vec<String> {
        self.relationships
            .iter()
            .filter(|r| r.kind == "author")
            .filter_map(|r| r.attributes.as_ref()?.name.clone())
            .collect()
    }

    pub fn cover_filename(&self) -> Option<String> {
        self.relationships
            .iter()
            .filter(|r| r.kind == "cover_art")
            .find_map(|r| r.attributes.as_ref()?.file_name.clone())
    }
}

impl SearchResponse {
    pub fn into_results(self, preferred_lang: Option<&str>) -> SearchResults {
        SearchResults {
            manga: self
                .data
                .into_iter()
                .map(|m| m.into_summary(preferred_lang))
                .collect(),
            total: self.total,
        }
    }
}

impl FeedResponse {
    pub fn into_summaries(self) -> Vec<ChapterSummary> {
        self.data.into_iter().map(|m| m.into_summary()).collect()
    }
}

impl MangaAttributes {
    pub fn title(&self, preferred_lang: Option<&str>) -> Option<&str> {
        preferred_lang
            .and_then(|lang| self.title_in(lang))
            .or_else(|| self.title_in("en"))
            .or_else(|| self.title.get("ja-ro"))
            .or_else(|| self.title.first_key_value().map(|(_, v)| v))
            .map(String::as_str)
    }

    pub fn description(&self, preferred_lang: Option<&str>) -> Option<&str> {
        preferred_lang
            .and_then(|lang| self.description.get(lang))
            .or_else(|| self.description.get("en"))
            .or_else(|| self.description.first_key_value().map(|(_, v)| v))
            .map(String::as_str)
    }

    fn title_in(&self, lang: &str) -> Option<&String> {
        self.title
            .get(lang)
            .or_else(|| self.alt_titles.iter().find_map(|titles| titles.get(lang)))
    }
}

/// MangaDex can send an empty map as `[]` instead of `{}`.
fn map_or_empty_list<'de, D>(deserializer: D) -> Result<BTreeMap<String, String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum MapOrList {
        Map(BTreeMap<String, String>),
        List([String; 0]),
    }

    Ok(match MapOrList::deserialize(deserializer)? {
        MapOrList::Map(map) => map,
        MapOrList::List([]) => BTreeMap::new(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn titles(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(language, title)| (language.to_string(), title.to_string()))
            .collect()
    }

    // Builds attributes from (language, title) pairs.
    fn attributes(main: &[(&str, &str)]) -> MangaAttributes {
        MangaAttributes {
            title: titles(main),
            alt_titles: Vec::new(),
            description: Default::default(),
            status: "".to_string(),
        }
    }

    fn chapter(external_url: Option<&str>, is_unavailable: bool) -> ChapterAttributes {
        ChapterAttributes {
            volume: None,
            chapter: Some(String::from("1")),
            title: None,
            pages: 10,
            translated_language: String::from("en"),
            external_url: external_url.map(String::from),
            is_unavailable,
        }
    }

    fn relationship(kind: &str, name: Option<&str>) -> Relationship {
        Relationship {
            kind: String::from(kind),
            attributes: name.map(|name| RelationshipAttributes {
                name: Some(String::from(name)),
                file_name: None,
            }),
        }
    }

    #[test]
    fn preferred_language_beats_english() {
        let manga = attributes(&[("en", "English"), ("es", "Spanish")]);

        assert_eq!(manga.title(Some("es")), Some("Spanish"));
    }

    #[test]
    fn english_title_comes_first() {
        let manga = attributes(&[("de", "German"), ("en", "English"), ("ja-ro", "Romaji")]);

        assert_eq!(manga.title(None), Some("English"));
    }

    #[test]
    fn romanized_japanese_is_next() {
        let manga = attributes(&[("de", "German"), ("ja-ro", "Romaji")]);

        assert_eq!(manga.title(None), Some("Romaji"));
    }

    #[test]
    fn any_other_title_is_better_than_none() {
        let manga = attributes(&[("ko", "Korean")]);

        assert_eq!(manga.title(None), Some("Korean"));
    }

    #[test]
    fn no_titles_gives_none() {
        assert_eq!(attributes(&[]).title(None), None);
    }

    #[test]
    fn english_alt_title_beats_a_romanized_main_title() {
        let mut manga = attributes(&[("ja-ro", "Ookami to Koushinryou")]);
        manga.alt_titles = vec![
            titles(&[("fr", "Spice & Wolf (FR)")]),
            titles(&[("en", "Spice & Wolf")]),
        ];

        assert_eq!(manga.title(None), Some("Spice & Wolf"));
    }

    #[test]
    fn preferred_alt_title_beats_an_english_main_title() {
        let mut manga = attributes(&[("en", "English")]);
        manga.alt_titles = vec![titles(&[("es", "Spanish")])];

        assert_eq!(manga.title(Some("es")), Some("Spanish"));
    }

    #[test]
    fn normal_chapter_is_readable() {
        assert!(chapter(None, false).is_readable());
    }

    #[test]
    fn chapter_on_another_site_is_not_readable() {
        assert!(!chapter(Some("https://example.com"), false).is_readable());
    }

    #[test]
    fn unavailable_chapter_is_not_readable() {
        assert!(!chapter(None, true).is_readable());
        assert!(!chapter(Some("https://example.com"), true).is_readable());
    }

    #[test]
    fn links_to_other_sites_only_if_they_work() {
        let link = "https://example.com/chapter/1";

        assert_eq!(chapter(Some(link), false).outside_link(), Some(link));
        assert_eq!(chapter(Some(link), true).outside_link(), None);
        assert_eq!(chapter(None, false).outside_link(), None);
        for bad in ["javascript:alert(1)", "file:///C:/", "not a link", ""] {
            assert_eq!(chapter(Some(bad), false).outside_link(), None, "{bad}");
        }
    }

    #[test]
    fn description_follows_the_same_order_as_the_title() {
        let mut manga = attributes(&[("en", "Title")]);
        manga.description = titles(&[("de", "German"), ("en", "English"), ("es", "Spanish")]);

        assert_eq!(manga.description(Some("es")), Some("Spanish"));
        assert_eq!(manga.description(None), Some("English"));

        manga.description = titles(&[("ko", "Korean")]);
        assert_eq!(manga.description(None), Some("Korean"));
    }

    #[test]
    fn no_description_gives_none() {
        assert_eq!(attributes(&[("en", "Title")]).description(None), None);
    }

    #[test]
    fn collects_every_author_and_nobody_else() {
        let manga = MangaResponse {
            id: String::from("manga-1"),
            attributes: attributes(&[("en", "Title")]),
            relationships: vec![
                relationship("author", Some("Author A")),
                relationship("artist", Some("Artist")),
                relationship("author", Some("Author B")),
                relationship("author", None),
            ],
        };

        assert_eq!(manga.author_names(), ["Author A", "Author B"]);
    }

    #[test]
    fn collects_every_group_and_nobody_else() {
        let chapter = FeedChapter {
            id: String::from("chapter-1"),
            attributes: chapter(None, false),
            relationships: vec![
                relationship("scanlation_group", Some("Group A")),
                relationship("user", Some("Uploader")),
                relationship("scanlation_group", Some("Group B")),
                relationship("manga", None),
            ],
        };

        assert_eq!(chapter.group_names(), ["Group A", "Group B"]);
    }

    #[test]
    fn finds_the_cover_among_other_relationships() {
        let mut manga: MangaResponse = serde_json::from_value(serde_json::json!({
            "id": "manga-1",
            "attributes": {
                "title": { "en": "Title" },
                "altTitles": [],
                "description": {},
                "status": "ongoing"
            },
            "relationships": [
                { "id": "1", "type": "author", "attributes": { "name": "Author" } },
                { "id": "2", "type": "cover_art", "attributes": { "fileName": "cover.jpg" } }
            ]
        }))
        .unwrap();

        assert_eq!(manga.cover_filename().as_deref(), Some("cover.jpg"));

        manga.relationships.pop();
        assert_eq!(manga.cover_filename(), None);
    }
}
