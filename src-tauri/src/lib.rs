mod error;
mod startup;

use std::{collections::HashMap, path::PathBuf};

use sabiyomi_core::{
    error::CoreError,
    library::{LastRead, Library, ReadProgress},
    manga::{ChapterBatch, ChapterSummary, MangaSummary, SearchResults},
    mangadex::{
        client::Core,
        cover::{self, CoverSize},
        download,
    },
    updates,
};
use serde::Serialize;
use tauri::{Manager, State, WebviewWindowBuilder, ipc::Channel};

use crate::error::AppError;

#[derive(Clone, Serialize)]
struct DownloadedPage {
    path: PathBuf,
    total: usize,
}

#[tauri::command]
async fn list_library(state: State<'_, AppState>) -> Result<Vec<MangaSummary>, AppError> {
    state.library.list_manga().await.map_err(AppError::from)
}

#[tauri::command]
async fn get_manga(
    state: State<'_, AppState>,
    manga_id: String,
    lang: Option<String>,
) -> Result<MangaSummary, AppError> {
    let manga = state
        .library
        .load_manga(&manga_id)
        .await
        .map_err(AppError::from)?;

    match manga {
        Some(manga) => Ok(manga),
        None => state
            .core
            .fetch_manga(&manga_id, lang.as_deref())
            .await
            .map_err(AppError::from),
    }
}

#[tauri::command]
async fn list_library_chapters(
    state: State<'_, AppState>,
    manga_id: String,
) -> Result<Vec<ChapterSummary>, AppError> {
    state
        .library
        .list_chapters(&manga_id)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn download_chapter(
    state: State<'_, AppState>,
    manga: MangaSummary,
    chapter: ChapterSummary,
    on_page: Channel<DownloadedPage>,
) -> Result<Vec<PathBuf>, AppError> {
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
    .map_err(AppError::from)
}

#[tauri::command]
async fn download_cover(
    state: State<'_, AppState>,
    manga: MangaSummary,
    size: CoverSize,
) -> Result<Option<PathBuf>, AppError> {
    cover::download_cover(&state.core, &state.library, &manga, size)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn search_manga(
    state: State<'_, AppState>,
    title: String,
    preferred_lang: Option<String>,
    limit: Option<u32>,
    offset: Option<u32>,
) -> Result<SearchResults, AppError> {
    state
        .core
        .search_manga(&title, preferred_lang.as_deref(), limit, offset)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn load_progress(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<Option<ReadProgress>, AppError> {
    state
        .library
        .load_progress(&chapter_id)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn list_progress(
    state: State<'_, AppState>,
    chapter_ids: Vec<String>,
) -> Result<HashMap<String, ReadProgress>, AppError> {
    state
        .library
        .list_progress(&chapter_ids)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn list_last_read(state: State<'_, AppState>) -> Result<Vec<LastRead>, AppError> {
    state.library.list_last_read().await.map_err(AppError::from)
}

#[tauri::command]
async fn save_progress(
    state: State<'_, AppState>,
    chapter_id: String,
    manga_id: String,
    chapter_number: Option<String>,
    progress: ReadProgress,
) -> Result<(), AppError> {
    state
        .library
        .save_progress(&chapter_id, &progress, &manga_id, chapter_number.as_deref())
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn fetch_chapter_batch(
    state: State<'_, AppState>,
    manga_id: String,
    lang: String,
    limit: u32,
    offset: u32,
) -> Result<ChapterBatch, AppError> {
    state
        .core
        .fetch_chapter_batch(&manga_id, &lang, limit, offset)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn fetch_chapters(
    state: State<'_, AppState>,
    manga_id: String,
    lang: String,
    limit: Option<u32>,
) -> Result<Vec<ChapterSummary>, AppError> {
    state
        .core
        .fetch_chapters(&manga_id, &lang, limit)
        .await
        .map_err(AppError::from)
}

#[tauri::command]
async fn newer_version(state: State<'_, AppState>) -> Result<Option<String>, AppError> {
    updates::newer_version(&state.core.client)
        .await
        .map_err(AppError::from)
}

struct AppState {
    core: Core,
    library: Library,
}

impl AppState {
    async fn new(data_folder: PathBuf) -> Result<Self, CoreError> {
        Ok(Self {
            library: Library::new(data_folder).await?,
            core: Core::new()?,
        })
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_folder = app.path().app_data_dir()?;

            match tauri::async_runtime::block_on(AppState::new(data_folder.clone())) {
                Ok(state) => app.manage(state),
                Err(e) => {
                    startup::show_error_and_exit(&e, &data_folder);
                    return Ok(());
                }
            };

            // Made here instead of by Tauri, so there's no empty window if the library won't open.
            for window in &app.config().app.windows {
                WebviewWindowBuilder::from_config(app.handle(), window)?.build()?;
            }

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
            newer_version,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
