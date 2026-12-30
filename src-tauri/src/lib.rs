pub mod cli;
pub mod commands;

use commands::AppState;
use fl_library::LibraryStore;
use fl_sources::SourceClient;
use std::path::PathBuf;

pub fn build_state() -> AppState {
    let data_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Folio");
    let download_dir = dirs::download_dir()
        .unwrap_or_else(|| data_dir.join("Downloads"))
        .join("Folio");

    let store = LibraryStore::new(data_dir, download_dir)
        .expect("failed to initialize Folio library store");

    AppState {
        sources: SourceClient::new(),
        store,
    }
}

pub fn run() {
    let state = build_state();
    tauri::Builder::default()
        .manage(state)
        .invoke_handler(tauri::generate_handler![
            commands::search_catalog,
            commands::get_manga_chapters,
            commands::get_chapter_pages,
            commands::fetch_text_preview,
            commands::download_item,
            commands::download_chapter_cbz,
            commands::list_library,
            commands::toggle_favorite,
            commands::save_progress,
            commands::remove_library_item,
            commands::get_settings,
            commands::save_settings,
            commands::add_opds_feed,
            commands::remove_opds_feed,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Folio");
}
