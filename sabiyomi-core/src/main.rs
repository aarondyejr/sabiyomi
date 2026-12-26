use sabiyomi_core::error::{CoreError, Result};
use sabiyomi_core::mangadex::client::Core;
use sabiyomi_core::mangadex::download::{page_filename, save_page};
use std::path::Path;

#[tokio::main]
async fn main() -> Result<()> {
    let core = Core::new()?;

    let response = core
        .fetch_chapter(String::from("a54c491c-8e4c-4e97-8873-5b79e59da210"))
        .await?;

    let first_chapter = &response.chapter.data[0];

    let page_url = format!(
        "{}/data/{}/{}",
        response.base_url, response.chapter.hash, first_chapter
    );

    let page_bytes = core.fetch_page(&page_url).await?;

    let download_folder = Path::new("downloads");
    let Some(page_filename) = page_filename(0, first_chapter) else {
        return Err(CoreError::InvalidPage);
    };

    let page_path = download_folder.join(page_filename);

    save_page(&page_bytes, &page_path).await?;

    Ok(())
}
