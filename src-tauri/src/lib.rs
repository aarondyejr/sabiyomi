use std::path::PathBuf;

use sabiyomi_core::{
    cache::Cache,
    mangadex::{client::Core, download},
};
use tauri::{Manager, State};

#[tauri::command]
async fn download_chapter(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<Vec<PathBuf>, String> {
    download::download_chapter(&state.core, &state.cache, &chapter_id)
        .await
        .map_err(|e| e.to_string())
}

struct AppState {
    core: Core,
    cache: Cache,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(AppState {
                core: Core::new()?,
                cache: Cache::new(app.path().app_data_dir()?.join("downloads")),
            });

            Ok(())
        })
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![download_chapter])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
