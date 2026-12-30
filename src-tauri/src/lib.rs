use std::{collections::HashMap, path::PathBuf};

use sabiyomi_core::{
    library::{LastRead, Library, ReadProgress},
    manga::{ChapterBatch, ChapterSummary, MangaSummary, SearchResults},
    mangadex::{
        client::Core,
        cover::{self, CoverSize},
        download,
    },
};
use serde::Serialize;
use tauri::{Manager, State, ipc::Channel};

#[derive(Clone, Serialize)]
struct DownloadedPage {
    path: PathBuf,
    total: usize,
}

#[tauri::command]
async fn list_library(state: State<'_, AppState>) -> Result<Vec<MangaSummary>, String> {
    state.library.list_manga().await.map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_manga(
    state: State<'_, AppState>,
    manga_id: String,
    lang: Option<String>,
) -> Result<MangaSummary, String> {
    let manga = state
        .library
        .load_manga(&manga_id)
        .await
        .map_err(|e| e.to_string())?;

    match manga {
        Some(manga) => Ok(manga),
        None => state
            .core
            .fetch_manga(&manga_id, lang.as_deref())
            .await
            .map_err(|e| e.to_string()),
    }
}

#[tauri::command]
async fn list_library_chapters(
    state: State<'_, AppState>,
    manga_id: String,
) -> Result<Vec<ChapterSummary>, String> {
    state
        .library
        .list_chapters(&manga_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_chapter(
    state: State<'_, AppState>,
    manga: MangaSummary,
    chapter: ChapterSummary,
    on_page: Channel<DownloadedPage>,
) -> Result<Vec<PathBuf>, String> {
    download::download_chapter(
        &state.core,
        &state.library,
        &manga,
        &chapter,
        |path, total| {
            let _ = on_page.send(DownloadedPage { path, total });
        },
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn download_cover(
    state: State<'_, AppState>,
    manga: MangaSummary,
    size: CoverSize,
) -> Result<Option<PathBuf>, String> {
    cover::download_cover(&state.core, &state.library, &manga, size)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn search_manga(
    state: State<'_, AppState>,
    title: String,
    preferred_lang: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<SearchResults, String> {
    state
        .core
        .search_manga(&title, preferred_lang.as_deref(), limit, offset)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn load_progress(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<Option<ReadProgress>, String> {
    state
        .library
        .load_progress(&chapter_id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_progress(
    state: State<'_, AppState>,
    chapter_ids: Vec<String>,
) -> Result<HashMap<String, ReadProgress>, String> {
    state
        .library
        .list_progress(&chapter_ids)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_last_read(state: State<'_, AppState>) -> Result<Vec<LastRead>, String> {
    state
        .library
        .list_last_read()
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn save_progress(
    state: State<'_, AppState>,
    chapter_id: String,
    progress: ReadProgress,
) -> Result<(), String> {
    state
        .library
        .save_progress(&chapter_id, &progress)
        .await
        .map_err(|e| e.to_string())
}

// TODO: review changes (new command)
#[tauri::command]
async fn fetch_chapter_batch(
    state: State<'_, AppState>,
    manga_id: String,
    lang: String,
    limit: u32,
    offset: u32,
) -> Result<ChapterBatch, String> {
    state
        .core
        .fetch_chapter_batch(&manga_id, &lang, limit, offset)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn fetch_chapters(
    state: State<'_, AppState>,
    manga_id: String,
    lang: String,
    limit: Option<u32>,
) -> Result<Vec<ChapterSummary>, String> {
    state
        .core
        .fetch_chapters(&manga_id, &lang, limit)
        .await
        .map_err(|e| e.to_string())
}

struct AppState {
    core: Core,
    library: Library,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_folder = app.path().app_data_dir()?;

            let library = tauri::async_runtime::block_on(Library::new(data_folder))?;

            app.manage(AppState {
                core: Core::new()?,
                library,
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            download_chapter,
            download_cover,
            load_progress,
            save_progress,
            search_manga,
            fetch_chapters,
            fetch_chapter_batch,
            list_library,
            list_library_chapters,
            get_manga,
            list_last_read,
            list_progress,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
