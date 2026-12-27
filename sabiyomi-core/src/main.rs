use std::path::PathBuf;

use sabiyomi_core::{
    cache::Cache,
    error::Result,
    mangadex::{client::Core, download::download_chapter},
};

#[tokio::main]
async fn main() -> Result<()> {
    let core = Core::new()?;
    let cache = Cache::new(PathBuf::from("downloads"));

    let result = download_chapter(&core, &cache, "a54c491c-8e4c-4e97-8873-5b79e59da210").await?;

    println!("Download result: {:?}", result);

    Ok(())
}
