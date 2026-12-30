//! Tauri 2 IPC commands bridging the Svelte 5 interface with `fl-sources` and `fl-library`.

use fl_core::{
    BookContent, BookFormat, CatalogItem, Chapter, ChapterPages, LibraryEntry, SearchQuery,
    SearchResult, Settings, VolumeGroup, group_chapters_by_volume,
};
use fl_library::{DownloadOutcome, LibraryStore, VolumeDownloadOutcome};
use fl_sources::SourceClient;
use std::path::PathBuf;
use std::process::Command;
use tauri::{AppHandle, Emitter, State};

pub struct AppState {
    pub sources: SourceClient,
    pub store: LibraryStore,
}

#[tauri::command]
pub async fn search_catalog(
    app: AppHandle,
    state: State<'_, AppState>,
    mut query: SearchQuery,
    request_id: Option<String>,
) -> Result<SearchResult, String> {
    let settings = state
        .store
        .load_settings()
        .map_err(|e| e.to_string())?;
    if query.content_ratings.is_empty() {
        query.content_ratings = settings.content_ratings.clone();
    }
    let req_id = request_id.unwrap_or_default();
    Ok(state
        .sources
        .search_streaming(&req_id, &query, &settings.opds_feeds, |batch| {
            let _ = app.emit("search-batch", batch);
        })
        .await)
}

#[tauri::command]
pub async fn get_manga_chapters(
    state: State<'_, AppState>,
    manga_id: String,
    language: Option<String>,
    limit: Option<u32>,
    deduplicate: Option<bool>,
) -> Result<Vec<Chapter>, String> {
    let settings = state.store.load_settings().unwrap_or_default();
    state
        .sources
        .get_manga_chapters(
            &manga_id,
            language.as_deref(),
            limit.unwrap_or(400),
            deduplicate.unwrap_or(true),
            &settings.content_ratings,
        )
        .await
}

#[tauri::command]
pub async fn get_manga_volumes(
    state: State<'_, AppState>,
    manga_id: String,
    language: Option<String>,
    deduplicate: Option<bool>,
) -> Result<Vec<VolumeGroup>, String> {
    let settings = state.store.load_settings().unwrap_or_default();
    let dedup = deduplicate.unwrap_or(true);
    let chapters = state
        .sources
        .get_manga_chapters(
            &manga_id,
            language.as_deref(),
            500,
            dedup,
            &settings.content_ratings,
        )
        .await?;
    Ok(group_chapters_by_volume(chapters, false))
}

#[tauri::command]
pub async fn get_chapter_pages(
    state: State<'_, AppState>,
    chapter_id: String,
) -> Result<ChapterPages, String> {
    state.sources.get_chapter_pages(&chapter_id).await
}

#[tauri::command]
pub async fn load_book_content(
    state: State<'_, AppState>,
    item: CatalogItem,
    local_path: Option<String>,
) -> Result<BookContent, String> {
    state
        .sources
        .load_book_content(&item, local_path.as_deref())
        .await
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
    custom_dir: Option<String>,
) -> Result<DownloadOutcome, String> {
    state
        .store
        .download_file(
            state.sources.http(),
            &item,
            format,
            &url,
            custom_dir.as_deref(),
            |progress| {
                let _ = app.emit("download-progress", progress);
            },
        )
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
    custom_dir: Option<String>,
) -> Result<DownloadOutcome, String> {
    let pages = state.sources.get_chapter_pages(&chapter.id).await?;
    let urls = if data_saver && !pages.data_saver_pages.is_empty() {
        pages.data_saver_pages
    } else {
        pages.pages
    };
    state
        .store
        .download_chapter_cbz(
            state.sources.http(),
            &item,
            &chapter,
            &urls,
            custom_dir.as_deref(),
            |progress| {
                let _ = app.emit("download-progress", progress);
            },
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_volume(
    app: AppHandle,
    state: State<'_, AppState>,
    item: CatalogItem,
    volume_label: String,
    chapters: Vec<Chapter>,
    data_saver: bool,
    mode: Option<String>,
    custom_dir: Option<String>,
) -> Result<VolumeDownloadOutcome, String> {
    let settings = state.store.load_settings().unwrap_or_default();
    let resolved_mode = mode.unwrap_or(settings.volume_download_mode);
    let sources = state.sources.clone();

    state
        .store
        .download_volume(
            state.sources.http(),
            &item,
            &volume_label,
            chapters,
            &resolved_mode,
            custom_dir.as_deref(),
            |ch_id: String| {
                let sources = sources.clone();
                async move {
                    let pages = sources.get_chapter_pages(&ch_id).await?;
                    Ok(if data_saver && !pages.data_saver_pages.is_empty() {
                        pages.data_saver_pages
                    } else {
                        pages.pages
                    })
                }
            },
            |progress| {
                let _ = app.emit("download-progress", progress);
            },
        )
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn pick_download_folder(
    state: State<'_, AppState>,
) -> Result<Option<String>, String> {
    let current = state
        .store
        .resolve_download_dir(None)
        .unwrap_or_else(|_| PathBuf::from("."));

    let picked = rfd::AsyncFileDialog::new()
        .set_title("Choose Folio Download Folder")
        .set_directory(&current)
        .pick_folder()
        .await;

    let Some(handle) = picked else {
        return Ok(None);
    };

    let chosen = handle.path().to_string_lossy().into_owned();
    state
        .store
        .set_download_dir(chosen.clone())
        .map_err(|e| e.to_string())?;
    Ok(Some(chosen))
}

#[tauri::command]
pub fn open_path_in_explorer(
    state: State<'_, AppState>,
    path: Option<String>,
) -> Result<(), String> {
    let target = match path.filter(|p| !p.trim().is_empty()) {
        Some(p) => PathBuf::from(p),
        None => state
            .store
            .resolve_download_dir(None)
            .map_err(|e| e.to_string())?,
    };

    #[cfg(target_os = "windows")]
    {
        if target.is_file() {
            Command::new("explorer")
                .arg(format!("/select,{}", target.display()))
                .spawn()
                .map_err(|e| e.to_string())?;
        } else {
            Command::new("explorer")
                .arg(&target)
                .spawn()
                .map_err(|e| e.to_string())?;
        }
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&target)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let open_target = if target.is_file() {
            target.parent().unwrap_or(&target).to_path_buf()
        } else {
            target
        };
        Command::new("xdg-open")
            .arg(&open_target)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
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
