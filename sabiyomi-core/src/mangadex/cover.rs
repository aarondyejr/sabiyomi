use std::path::PathBuf;

use serde::Deserialize;

use crate::{
    error::Result,
    library::Library,
    manga::MangaSummary,
    mangadex::{client::Core, download::write_atomic},
};

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoverSize {
    Small,
    Medium,
}

impl CoverSize {
    /// MangaDex only has these two, by their width in pixels.
    fn width(self) -> u32 {
        match self {
            Self::Small => 256,
            Self::Medium => 512,
        }
    }
}

/// Gives back the path of a manga's cover, downloading it if needed.
/// `None` means the manga doesn't have one.
pub async fn download_cover(
    core: &Core,
    library: &Library,
    manga: &MangaSummary,
    size: CoverSize,
) -> Result<Option<PathBuf>> {
    let Some(cover) = &manga.cover else {
        return Ok(None);
    };

    let filename = format!("{cover}.{}.jpg", size.width());
    let path = library.get_cover_path(&manga.id, &filename);

    // IDs never clash, so covers can share the chapter locks.
    let cover_lock = library.chapter_lock(manga.id.clone()).await;
    let _guard = cover_lock.lock().await;

    if !path.is_file() {
        let url = format!("{}/covers/{}/{}", core.uploads_url, manga.id, filename);
        let image = core.fetch_page(&url).await?;
        write_atomic(&image.bytes, &path).await?;
    }

    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tempfile::{TempDir, tempdir};
    use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

    use super::*;

    // Fails the test unless it's asked for exactly `requests` times.
    async fn setup(
        response: ResponseTemplate,
        requests: u64,
    ) -> (MockServer, Core, TempDir, Library) {
        let server = MockServer::start().await;
        Mock::given(path("/covers/manga-1/cover.png.512.jpg"))
            .respond_with(response)
            .expect(requests)
            .mount(&server)
            .await;

        let mut core = Core::new().unwrap();
        core.uploads_url = server.uri();

        let dir = tempdir().unwrap();
        let library = Library::new(dir.path().to_path_buf()).await.unwrap();

        (server, core, dir, library)
    }

    fn manga(cover: Option<&str>) -> MangaSummary {
        MangaSummary {
            id: String::from("manga-1"),
            title: String::from("Manga"),
            description: None,
            status: String::from("ongoing"),
            cover: cover.map(String::from),
            authors: Vec::new(),
        }
    }

    #[tokio::test]
    async fn cover_is_downloaded_once_even_when_asked_twice_at_once() {
        let response = ResponseTemplate::new(200)
            .set_body_bytes(b"image")
            .set_delay(Duration::from_millis(50));
        let (_server, core, dir, library) = setup(response, 1).await;
        let manga = manga(Some("cover.png"));

        let (first, second) = tokio::join!(
            download_cover(&core, &library, &manga, CoverSize::Medium),
            download_cover(&core, &library, &manga, CoverSize::Medium),
        );

        let expected = dir.path().join("covers/manga-1/cover.png.512.jpg");
        assert_eq!(first.unwrap(), Some(expected.clone()));
        assert_eq!(second.unwrap(), Some(expected.clone()));
        assert_eq!(std::fs::read(expected).unwrap(), b"image");
    }

    #[tokio::test]
    async fn sizes_are_saved_separately() {
        let response = ResponseTemplate::new(200).set_body_bytes(b"medium");
        let (server, core, dir, library) = setup(response, 1).await;
        Mock::given(path("/covers/manga-1/cover.png.256.jpg"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"small"))
            .expect(1)
            .mount(&server)
            .await;
        let manga = manga(Some("cover.png"));

        for (size, content) in [(CoverSize::Small, "small"), (CoverSize::Medium, "medium")] {
            let path = download_cover(&core, &library, &manga, size)
                .await
                .unwrap()
                .unwrap();

            assert!(path.starts_with(dir.path()));
            assert_eq!(std::fs::read_to_string(path).unwrap(), content);
        }
    }

    #[tokio::test]
    async fn manga_without_a_cover_gives_none() {
        let (_server, core, _dir, library) = setup(ResponseTemplate::new(200), 0).await;

        let cover = download_cover(&core, &library, &manga(None), CoverSize::Medium)
            .await
            .unwrap();

        assert_eq!(cover, None);
    }

    #[tokio::test]
    async fn failed_download_leaves_nothing_behind() {
        let (_server, core, dir, library) = setup(ResponseTemplate::new(404), 1).await;

        let result = download_cover(
            &core,
            &library,
            &manga(Some("cover.png")),
            CoverSize::Medium,
        )
        .await;

        assert!(result.is_err());
        assert!(!dir.path().join("covers/manga-1").exists());
    }
}
