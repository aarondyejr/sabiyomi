use std::path::PathBuf;

use sabiyomi_core::{
    error::Result,
    mangadex::{client::Core, download::download_chapter},
};

#[tokio::main]
async fn main() -> Result<()> {
    let core = Core::new()?;

    let result = download_chapter(
        &core,
        "a54c491c-8e4c-4e97-8873-5b79e59da210".to_string(),
        PathBuf::from("downloads"),
    )
    .await?;

    println!("Download result: {:?}", result);

    Ok(())
}
