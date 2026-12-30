use std::path::PathBuf;

use crate::{
    error::Result,
    library::Library,
    manga::MangaSummary,
    mangadex::{client::Core, download::write_atomic},
};

/// Gives back the path of a manga's cover, downloading it if needed.
/// `None` means the manga doesn't have one.
pub async fn download_cover(
    core: &Core,
    library: &Library,
    manga: &MangaSummary,
) -> Result<Option<PathBuf>> {
    let Some(cover) = &manga.cover else {
        return Ok(None);
    };

    // The medium version, 512 pixels wide. Sharp enough for the manga page.
    let filename = format!("{cover}.512.jpg");
    let path = library.get_cover_path(&manga.id, &filename);

    // Chapter and manga IDs never clash, so covers can share these locks.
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

    // A server with one cover on it. The test fails unless it's asked
    // for exactly `requests` times.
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
            download_cover(&core, &library, &manga),
            download_cover(&core, &library, &manga),
        );

        // The window is only allowed to read from this folder.
        let expected = dir.path().join("covers/manga-1/cover.png.512.jpg");
        assert_eq!(first.unwrap(), Some(expected.clone()));
        assert_eq!(second.unwrap(), Some(expected.clone()));
        assert_eq!(std::fs::read(expected).unwrap(), b"image");
    }

    #[tokio::test]
    async fn manga_without_a_cover_gives_none() {
        let (_server, core, _dir, library) = setup(ResponseTemplate::new(200), 0).await;

        let cover = download_cover(&core, &library, &manga(None)).await.unwrap();

        assert_eq!(cover, None);
    }

    #[tokio::test]
    async fn failed_download_leaves_nothing_behind() {
        let (_server, core, dir, library) = setup(ResponseTemplate::new(404), 1).await;

        let result = download_cover(&core, &library, &manga(Some("cover.png"))).await;

        assert!(result.is_err());
        assert!(!dir.path().join("covers/manga-1").exists());
    }
}
