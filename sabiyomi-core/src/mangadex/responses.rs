use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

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
}

impl MangaAttributes {
    pub fn title(&self, preferred_lang: Option<&str>) -> Option<&str> {
        preferred_lang
            .and_then(|lang| self.title.get(lang))
            .or_else(|| self.title.get("en"))
            .or_else(|| self.title.get("ja-ro"))
            .or_else(|| self.title.first_key_value().map(|(_, v)| v))
            .map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Builds attributes from (language, title) pairs.
    fn attributes(titles: &[(&str, &str)]) -> MangaAttributes {
        MangaAttributes {
            title: titles
                .iter()
                .map(|(language, title)| (language.to_string(), title.to_string()))
                .collect(),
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
}
