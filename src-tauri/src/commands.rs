//! Tauri 2 IPC commands bridging the Svelte 5 interface with `fl-sources` and `fl-library`.

use fl_core::{
    BookFormat, CatalogItem, Chapter, ChapterPages, LibraryEntry, SearchQuery, SearchResult,
    Settings,
};
use fl_library::{DownloadOutcome, LibraryStore};
use fl_sources::SourceClient;
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub sources: SourceClient,
    pub store: LibraryStore,
}

#[tauri::command]
pub async fn search_catalog(
    state: State<'_, AppState>,
    query: SearchQuery,
) -> Result<SearchResult, String> {
    let settings = state
        .store
        .load_settings()
        .map_err(|e| e.to_string())?;
    Ok(state.sources.search(&query, &settings.opds_feeds).await)
}

#[tauri::command]
pub async fn get_manga_chapters(
    state: State<'_, AppState>,
    manga_id: String,
    language: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<Chapter>, String> {
    state
        .sources
        .get_manga_chapters(&manga_id, language.as_deref(), limit.unwrap_or(60))
        .await
}

#[tauri::command]
pub async fn get_chapter_pages(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<ChapterPages, String> {
    state.sources.get_chapter_pages(&chapter_id).await
}

#[tauri::command]
pub async fn fetch_text_preview(
    state: State<'_, AppState>,
    url: String,
) -> Result<String, String> {
    state.sources.fetch_text_preview(&url).await
}

#[tauri::command]
pub async fn download_item(
    app: AppHandle,
    state: State<'_, AppState>,
    item: CatalogItem,
    format: BookFormat,
    url: String,
) -> Result<DownloadOutcome, String> {
    state
        .store
        .download_file(state.sources.http(), &item, format, &url, |progress| {
            let _ = app.emit("download-progress", progress);
        })
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_chapter_cbz(
    app: AppHandle,
    state: State<'_, AppState>,
    item: CatalogItem,
    chapter: Chapter,
    data_saver: bool,
) -> Result<DownloadOutcome, String> {
    let pages = state.sources.get_chapter_pages(&chapter.id).await?;
    let urls = if data_saver && !pages.data_saver_pages.is_empty() {
        pages.data_saver_pages
    } else {
        pages.pages
    };
    state
        .store
        .download_chapter_cbz(state.sources.http(), &item, &chapter, &urls, |progress| {
            let _ = app.emit("download-progress", progress);
        })
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_library(state: State<'_, AppState>) -> Result<Vec<LibraryEntry>, String> {
    state.store.load_entries().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn toggle_favorite(
    state: State<'_, AppState>,
    item: CatalogItem,
) -> Result<LibraryEntry, String> {
    state.store.toggle_favorite(item).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_progress(
    state: State<'_, AppState>,
    item: CatalogItem,
    progress_percent: f32,
    last_chapter_id: Option<String>,
    last_page: Option<u32>,
) -> Result<LibraryEntry, String> {
    state
        .store
        .save_progress(item, progress_percent, last_chapter_id, last_page)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_library_item(
    state: State<'_, AppState>,
    item_id: String,
    delete_file: bool,
) -> Result<bool, String> {
    state
        .store
        .remove_entry(&item_id, delete_file)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    state.store.load_settings().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn save_settings(state: State<'_, AppState>, settings: Settings) -> Result<(), String> {
    state.store.save_settings(&settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_opds_feed(
    state: State<'_, AppState>,
    name: String,
    url: String,
) -> Result<Settings, String> {
    state.store.add_opds_feed(name, url).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_opds_feed(state: State<'_, AppState>, feed_id: String) -> Result<Settings, String> {
    state.store.remove_opds_feed(&feed_id).map_err(|e| e.to_string())
}
