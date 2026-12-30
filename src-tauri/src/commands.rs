//! Tauri 2 IPC commands bridging the Svelte 5 interface with `fl-sources` and `fl-library`.

use fl_core::{
    BookContent, BookFormat, CatalogItem, Chapter, ChapterPages, LibraryEntry, MediaKind,
    ReadingStatus, SearchQuery, SearchResult, Settings, SourceId, VolumeGroup,
    group_chapters_by_volume,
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

#[tauri::command]
pub fn set_reading_status(
    state: State<'_, AppState>,
    item: CatalogItem,
    status: ReadingStatus,
) -> Result<LibraryEntry, String> {
    state
        .store
        .set_reading_status(item, status)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn set_collections(
    state: State<'_, AppState>,
    item: CatalogItem,
    collections: Vec<String>,
) -> Result<LibraryEntry, String> {
    state
        .store
        .set_collections(item, collections)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn add_bookmark(
    state: State<'_, AppState>,
    item: CatalogItem,
    label: String,
    chapter_id: Option<String>,
    chapter_index: Option<usize>,
    page: Option<u32>,
) -> Result<LibraryEntry, String> {
    state
        .store
        .add_bookmark(item, label, chapter_id, chapter_index, page)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn remove_bookmark(
    state: State<'_, AppState>,
    item_id: String,
    bookmark_id: String,
) -> Result<Option<LibraryEntry>, String> {
    state
        .store
        .remove_bookmark(&item_id, &bookmark_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn list_cbz_pages(cbz_path: String) -> Result<Vec<String>, String> {
    let entries = fl_sources::reader::list_cbz_image_entries(std::path::Path::new(&cbz_path))?;
    let base = if cfg!(target_os = "windows") {
        "http://folio-img.localhost/cbz"
    } else {
        "folio-img://localhost/cbz"
    };
    let enc_path = urlencoding::encode(&cbz_path);
    Ok(entries
        .into_iter()
        .map(|entry| format!("{base}?path={enc_path}&entry={}", urlencoding::encode(&entry)))
        .collect())
}

#[tauri::command]
pub async fn open_local_file(state: State<'_, AppState>) -> Result<Option<LibraryEntry>, String> {
    let current = state
        .store
        .resolve_download_dir(None)
        .unwrap_or_else(|_| PathBuf::from("."));

    let picked = rfd::AsyncFileDialog::new()
        .set_title("Open Local Book or Manga Archive")
        .set_directory(&current)
        .add_filter("Books & Manga", &["epub", "cbz", "pdf", "txt", "html", "htm"])
        .pick_file()
        .await;

    let Some(handle) = picked else {
        return Ok(None);
    };

    let path = handle.path().to_path_buf();
    let path_str = path.to_string_lossy().into_owned();
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Local File")
        .to_string();

    let (kind, format) = match ext.as_str() {
        "cbz" => (MediaKind::Manga, BookFormat::Cbz),
        "pdf" => (MediaKind::Paper, BookFormat::Pdf),
        "txt" => (MediaKind::Book, BookFormat::Txt),
        "html" | "htm" => (MediaKind::Book, BookFormat::Html),
        _ => (MediaKind::Book, BookFormat::Epub),
    };

    let item = CatalogItem {
        id: format!("local:{path_str}"),
        source: SourceId::Opds,
        kind,
        title,
        subtitle: Some("Local File".into()),
        authors: vec!["Local Library".into()],
        year: None,
        language: Some("en".into()),
        description: Some(format!("Opened from local disk: {path_str}")),
        cover_url: None,
        source_url: None,
        tags: vec!["Local".into(), format.badge().to_string()],
        rating: None,
        downloads: None,
        status: Some("Local".into()),
        isbn: None,
        formats: vec![],
        chapter_count: None,
    };

    let file_size = std::fs::metadata(&path).ok().map(|m| m.len());
    let entry = LibraryEntry {
        item: item.clone(),
        local_path: Some(path_str),
        format: Some(format),
        file_size,
        sha256: None,
        added_at: chrono::Utc::now(),
        last_opened_at: Some(chrono::Utc::now()),
        progress_percent: 0.0,
        last_chapter_id: None,
        last_page: Some(1),
        favorite: false,
        status: ReadingStatus::Reading,
        collections: vec!["Local Files".into()],
        bookmarks: vec![],
    };

    state.store.upsert_entry(entry.clone()).map_err(|e| e.to_string())?;
    Ok(Some(entry))
}
