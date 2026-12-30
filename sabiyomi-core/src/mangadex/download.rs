use std::{
    io,
    path::{Path, PathBuf},
};

use futures::{StreamExt, TryStreamExt, stream};
use reqwest::StatusCode;
use tokio::{
    fs::{self, File},
    io::AsyncWriteExt,
    sync::Mutex,
};

use crate::{
    error::{CoreError, Result},
    library::{Library, SavedChapter},
    manga::{ChapterSummary, MangaSummary},
    mangadex::{client::Core, responses::ReportPayload},
};

const RETRIES: u32 = 3;
const PAGES_AT_ONCE: usize = 6;

pub fn page_filename(pos: usize, original: &str) -> Option<String> {
    let ext = Path::new(original).extension()?.to_str()?;

    Some(format!("{:03}.{}", pos + 1, ext))
}

pub async fn write_atomic(bytes: &[u8], path: &Path) -> Result<()> {
    let Some(parent) = path.parent() else {
        return Err(CoreError::InvalidParent(path.to_path_buf()));
    };

    let part = path.with_added_extension("part");

    tokio::fs::create_dir_all(parent).await?;

    let write_result = async {
        let mut file = File::create(&part).await?;
        file.write_all(bytes).await?;
        file.flush().await?;
        file.sync_all().await?;
        drop(file);

        fs::rename(&part, path).await?;

        Ok::<(), io::Error>(())
    }
    .await;

    if let Err(e) = write_result {
        let _ = fs::remove_file(&part).await;
        return Err(CoreError::Io(e));
    }

    Ok(())
}

/// Gives back every page's path once they're all on disk. `on_page` gets each
/// one as soon as it's ready, in reading order.
pub async fn download_chapter(
    core: &Core,
    library: &Library,
    manga: &MangaSummary,
    chapter: &ChapterSummary,
    mut on_page: impl FnMut(PathBuf, usize),
) -> Result<Vec<PathBuf>> {
    let chapter_id = &chapter.id;

    let chapter_folder = library.get_chapter_folder(chapter_id);

    let chapter_lock = library.chapter_lock(chapter_id.to_string()).await;
    let _guard = chapter_lock.lock().await;

    if let Some(chapter) = library.load_chapter(chapter_id).await? {
        return Ok(chapter
            .pages
            .iter()
            .map(|name| chapter_folder.join(name))
            .collect());
    }

    let response = core.fetch_chapter(chapter_id).await?;

    let current_server = Mutex::new(response.base_url);

    let jobs: Vec<_> = response
        .chapter
        .data
        .iter()
        .enumerate()
        .map(|(pos, filename)| {
            download_page(
                core,
                &current_server,
                &response.chapter.hash,
                chapter_id,
                &chapter_folder,
                filename,
                pos,
            )
        })
        .collect();

    let total = jobs.len();

    let local_names: Vec<String> = stream::iter(jobs)
        .buffered(PAGES_AT_ONCE)
        // `buffered` keeps the pages in order.
        .inspect_ok(|name| on_page(chapter_folder.join(name), total))
        .try_collect()
        .await?;

    let paths = local_names
        .iter()
        .map(|name| chapter_folder.join(name))
        .collect();

    let saved_chapter = SavedChapter {
        hash: response.chapter.hash,
        pages: local_names,
    };

    library.save_manga(manga).await?;
    library
        .save_chapter(&manga.id, chapter, &saved_chapter)
        .await?;

    Ok(paths)
}

pub async fn download_page(
    core: &Core,
    current_server: &Mutex<String>,
    hash: &str,
    chapter_id: &str,
    chapter_folder: &Path,
    filename: &String,
    pos: usize,
) -> Result<String> {
    let Some(local_name) = page_filename(pos, filename) else {
        return Err(CoreError::InvalidPage(filename.to_string()));
    };

    let path = chapter_folder.join(&local_name);

    if !path.is_file() {
        let page = fetch_page_with_retry(core, current_server, hash, filename, chapter_id, pos + 1)
            .await?;
        write_atomic(&page, &path).await?;
    }

    Ok(local_name)
}

pub async fn fetch_page_with_retry(
    core: &Core,
    current_server: &Mutex<String>,
    hash: &str,
    filename: &str,
    chapter_id: &str,
    page: usize,
) -> Result<Vec<u8>> {
    let mut tries = 1;
    loop {
        // Locked only long enough to copy it.
        let server = current_server.lock().await.clone();

        let url = format!("{}/data/{}/{}", server, hash, filename);

        let timer = std::time::Instant::now();

        match core.fetch_page(&url).await {
            Ok(page) => {
                let payload = ReportPayload {
                    url,
                    success: true,
                    cached: page.cached,
                    bytes: page.bytes.len() as i64,
                    duration: timer.elapsed().as_millis(),
                };

                // In the background, so the page doesn't wait for it.
                let core = core.clone();
                tokio::spawn(async move {
                    let _ = core.report_server(payload).await;
                });

                return Ok(page.bytes);
            }
            Err(CoreError::Reqwest(e)) => {
                let status = e.status();

                if status == Some(StatusCode::TOO_MANY_REQUESTS) {
                    return Err(CoreError::RateLimited);
                }

                if status != Some(StatusCode::FORBIDDEN) {
                    let payload = ReportPayload {
                        url,
                        success: false,
                        cached: false,
                        bytes: 0,
                        duration: timer.elapsed().as_millis(),
                    };
                    let _ = core.report_server(payload).await;
                }

                if tries >= RETRIES {
                    return Err(CoreError::PageFailed {
                        page,
                        attempts: tries,
                        source: e,
                    });
                }

                let mut guard = current_server.lock().await;

                if *guard == server {
                    let chapter = core.fetch_chapter(chapter_id).await?;
                    *guard = chapter.base_url;
                }

                tries += 1;
            }
            Err(e) => return Err(e),
        };
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use serde_json::json;
    use tempfile::{TempDir, tempdir};
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{body_partial_json, method, path},
    };

    use super::*;

    #[test]
    fn first_page_is_numbered_001() {
        let original = "1-f7a76de1.png";

        let result = page_filename(0, original);

        assert_eq!(result, Some(String::from("001.png")));
    }

    #[test]
    fn tenth_page_keeps_its_jpg_extension() {
        let result = page_filename(9, "10-ab12.jpg");

        assert_eq!(result, Some(String::from("010.jpg")));
    }

    #[test]
    fn name_without_extension_returns_none() {
        let result = page_filename(0, "page");

        assert_eq!(result, None);
    }

    #[test]
    fn page_100_gets_no_extra_zeros() {
        let result = page_filename(99, "100-ab12.jpg");

        assert_eq!(result, Some(String::from("100.jpg")));
    }

    // Hands out `image_server`. Fails unless it gets exactly this many requests.
    async fn fake_mangadex(image_server: &str, lookups: u64, reports: u64) -> (MockServer, Core) {
        let api = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/at-home/server/chapter-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "result": "ok",
                "baseUrl": image_server,
                "chapter": { "hash": "abc", "data": ["1.png"], "dataSaver": ["1.jpg"] }
            })))
            .expect(lookups)
            .mount(&api)
            .await;

        Mock::given(method("POST"))
            .and(path("/report"))
            .and(body_partial_json(json!({ "success": false })))
            .respond_with(ResponseTemplate::new(200))
            .expect(reports)
            .mount(&api)
            .await;

        let mut core = Core::new().unwrap();
        core.base_url = api.uri();
        core.report_url = api.uri();

        (api, core)
    }

    // Gives the same answer to every request.
    async fn image_server(response: ResponseTemplate, requests: u64) -> MockServer {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/data/abc/1.png"))
            .respond_with(response)
            .expect(requests)
            .mount(&server)
            .await;

        server
    }

    #[tokio::test]
    async fn bad_server_is_reported_and_replaced() {
        let bad = image_server(ResponseTemplate::new(404), 1).await;
        let good = image_server(ResponseTemplate::new(200).set_body_bytes(b"image"), 1).await;
        let (_api, core) = fake_mangadex(&good.uri(), 1, 1).await;
        let current_server = Mutex::new(bad.uri());

        let bytes = fetch_page_with_retry(&core, &current_server, "abc", "1.png", "chapter-1", 1)
            .await
            .unwrap();

        assert_eq!(bytes, b"image");
        assert_eq!(*current_server.lock().await, good.uri());
    }

    #[tokio::test]
    async fn gives_up_after_three_tries() {
        let bad = image_server(ResponseTemplate::new(404), 3).await;
        let (_api, core) = fake_mangadex(&bad.uri(), 2, 3).await;
        let current_server = bad.uri();

        let result = fetch_page_with_retry(
            &core,
            &Mutex::new(current_server),
            "abc",
            "1.png",
            "chapter-1",
            1,
        )
        .await;

        assert!(matches!(
            result,
            Err(CoreError::PageFailed {
                page: 1,
                attempts: 3,
                ..
            })
        ));
    }

    #[tokio::test]
    async fn rate_limit_stops_immediately() {
        let busy = image_server(ResponseTemplate::new(429), 1).await;
        let (_api, core) = fake_mangadex(&busy.uri(), 0, 0).await;
        let current_server = Mutex::new(busy.uri());

        let result =
            fetch_page_with_retry(&core, &current_server, "abc", "1.png", "chapter-1", 1).await;

        assert!(matches!(result, Err(CoreError::RateLimited)));
        assert_eq!(*current_server.lock().await, busy.uri());
    }

    async fn test_library() -> (TempDir, Library) {
        let dir = tempdir().unwrap();
        let library = Library::new(dir.path().to_path_buf()).await.unwrap();

        (dir, library)
    }

    fn manga() -> MangaSummary {
        MangaSummary {
            id: String::from("manga-1"),
            title: String::from("Manga"),
            description: None,
            status: String::from("ongoing"),
            cover: None,
            authors: Vec::new(),
        }
    }

    fn chapter(id: &str) -> ChapterSummary {
        ChapterSummary {
            id: String::from(id),
            volume: None,
            chapter_number: None,
            title: None,
            page_count: 1,
            language: String::from("en"),
            groups: Vec::new(),
            external_url: None,
            readable: true,
        }
    }

    // A one-page chapter. Fails if it's downloaded more than once.
    async fn add_chapter(server: &MockServer, id: &str, delay: Duration) {
        Mock::given(method("GET"))
            .and(path(format!("/at-home/server/{id}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "result": "ok",
                "baseUrl": server.uri(),
                "chapter": { "hash": id, "data": ["1.png"], "dataSaver": ["1.jpg"] }
            })))
            .expect(0..=1)
            .mount(server)
            .await;

        Mock::given(method("GET"))
            .and(path(format!("/data/{id}/1.png")))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_bytes(b"image")
                    .set_delay(delay),
            )
            .expect(0..=1)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn opening_a_chapter_twice_at_once_downloads_it_once() {
        let server = MockServer::start().await;
        add_chapter(&server, "chapter-6", Duration::from_millis(100)).await;
        let (_dir, library) = test_library().await;
        let mut core = Core::new().unwrap();
        core.base_url = server.uri();

        let (manga, six) = (manga(), chapter("chapter-6"));
        let (preload, click) = tokio::join!(
            download_chapter(&core, &library, &manga, &six, |_, _| {}),
            download_chapter(&core, &library, &manga, &six, |_, _| {}),
        );

        assert_eq!(preload.unwrap(), click.unwrap());
    }

    #[tokio::test]
    async fn hands_over_pages_in_order_as_they_arrive() {
        let server = MockServer::start().await;
        Mock::given(path("/at-home/server/chapter-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "result": "ok",
                "baseUrl": server.uri(),
                "chapter": { "hash": "abc", "data": ["1.png", "2.png", "3.png"], "dataSaver": [] }
            })))
            .mount(&server)
            .await;
        for (page, delay) in [(1, 100), (2, 0), (3, 50)] {
            Mock::given(path(format!("/data/abc/{page}.png")))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_body_bytes(b"image")
                        .set_delay(Duration::from_millis(delay)),
                )
                .mount(&server)
                .await;
        }
        let (_dir, library) = test_library().await;
        let mut core = Core::new().unwrap();
        core.base_url = server.uri();

        let (manga, one) = (manga(), chapter("chapter-1"));
        let mut pages = Vec::new();
        let paths = download_chapter(&core, &library, &manga, &one, |path, total| {
            assert!(path.is_file(), "handed over before it was saved");
            assert_eq!(total, 3);
            pages.push(path);
        })
        .await
        .unwrap();

        assert_eq!(pages.len(), 3);
        assert_eq!(pages, paths);

        download_chapter(&core, &library, &manga, &one, |_, _| {
            panic!("it was already downloaded");
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn a_slow_chapter_does_not_hold_up_another() {
        let server = MockServer::start().await;
        add_chapter(&server, "chapter-6", Duration::from_secs(5)).await;
        add_chapter(&server, "chapter-9", Duration::ZERO).await;
        let (_dir, library) = test_library().await;
        let mut core = Core::new().unwrap();
        core.base_url = server.uri();

        let (manga, six, nine) = (manga(), chapter("chapter-6"), chapter("chapter-9"));
        // `biased` starts them in order, so chapter 6 is always first.
        tokio::select! {
            biased;
            _ = download_chapter(&core, &library, &manga, &six, |_, _| {}) => {
                panic!("chapter 9 waited for chapter 6");
            }
            result = download_chapter(&core, &library, &manga, &nine, |_, _| {}) => {
                assert_eq!(result.unwrap().len(), 1);
            }
        }
    }

    #[tokio::test]
    async fn success_is_reported_with_its_details() {
        let good = image_server(
            ResponseTemplate::new(200)
                .set_body_bytes(b"image")
                .insert_header("X-Cache", "HIT"),
            1,
        )
        .await;
        let (api, core) = fake_mangadex(&good.uri(), 0, 0).await;
        let current_server = Mutex::new(good.uri());

        fetch_page_with_retry(&core, &current_server, "abc", "1.png", "chapter-1", 1)
            .await
            .unwrap();

        // The report is sent in the background.
        let mut requests = Vec::new();
        for _ in 0..100 {
            requests = api.received_requests().await.unwrap();
            if !requests.is_empty() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        assert_eq!(requests.len(), 1);
        let report: serde_json::Value = requests[0].body_json().unwrap();
        assert_eq!(report["url"], format!("{}/data/abc/1.png", good.uri()));
        assert_eq!(report["success"], true);
        assert_eq!(report["cached"], true);
        assert_eq!(report["bytes"], 5);
    }
}
