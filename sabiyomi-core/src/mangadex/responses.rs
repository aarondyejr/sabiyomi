use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::manga::{ChapterSummary, MangaSummary};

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
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaResponse {
    pub id: String,
    pub attributes: MangaAttributes,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MangaAttributes {
    pub title: BTreeMap<String, String>,
    pub alt_titles: Vec<BTreeMap<String, String>>,
}

/// One batch of a manga's chapters.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeedResponse {
    pub data: Vec<FeedChapter>,
    /// How many chapters there are in all, not just in this batch.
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
    /// Text, because of chapters like "12.5". Missing for most one-shots.
    pub chapter: Option<String>,
    pub title: Option<String>,
    pub pages: u32,
    pub translated_language: String,
    /// Set when the chapter is hosted on another site.
    pub external_url: Option<String>,
    pub is_unavailable: bool,
}

/// Something a chapter is linked to, like its manga or a scanlation group.
#[derive(Debug, Deserialize)]
pub struct Relationship {
    /// `type` is a reserved word in Rust, so it needs another name here.
    #[serde(rename = "type")]
    pub kind: String,
    /// Only filled in for the kinds asked for with `includes[]`.
    pub attributes: Option<RelationshipAttributes>,
}

#[derive(Debug, Deserialize)]
pub struct RelationshipAttributes {
    pub name: Option<String>,
}

impl ChapterAttributes {
    pub fn is_readable(&self) -> bool {
        self.external_url.is_none() && !self.is_unavailable
    }
}

impl FeedChapter {
    pub fn into_summary(self) -> ChapterSummary {
        let readable = self.attributes.is_readable();
        let groups = self.group_names();
        ChapterSummary {
            id: self.id,
            title: self.attributes.title,
            volume: self.attributes.volume,
            chapter_number: self.attributes.chapter,
            page_count: self.attributes.pages,
            external_url: self.attributes.external_url,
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

        MangaSummary { id: self.id, title }
    }
}

impl SearchResponse {
    pub fn into_summaries(self, preferred_lang: Option<&str>) -> Vec<MangaSummary> {
        self.data
            .into_iter()
            .map(|m| m.into_summary(preferred_lang))
            .collect()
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

    fn title_in(&self, lang: &str) -> Option<&String> {
        self.title
            .get(lang)
            .or_else(|| self.alt_titles.iter().find_map(|titles| titles.get(lang)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Builds attributes from (language, title) pairs.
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

    #[test]
    fn preferred_language_beats_english() {
        let manga = attributes(&[("en", "English"), ("es", "Spanish")]);

        assert_eq!(manga.title(Some("es")), Some("Spanish"));
    }

    // "de" sorts before "en", so taking the first title would fail this.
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

    // The real case: Spice & Wolf's main title is only in romanized Japanese.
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
}
