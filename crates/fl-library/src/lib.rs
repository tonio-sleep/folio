//! Local library index, settings persistence, disk cover cache, concurrent streaming
//! downloads with SHA-256 verification, and zero-duplicate MangaDex volume CBZ packaging.

use chrono::Utc;
use fl_core::{
    BookFormat, CatalogItem, Chapter, DownloadProgress, LibraryEntry, MediaKind, OpdsFeed,
    Settings, deduplicate_chapters, normalize_number_key, sanitize_filename,
};
use futures_util::{StreamExt, stream};
use reqwest::Client;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use thiserror::Error;
use zip::write::SimpleFileOptions;

#[derive(Debug, Error)]
pub enum LibraryError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Network error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("Archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, LibraryError>;

/// Metadata returned when a single book or chapter download finishes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOutcome {
    pub local_path: String,
    pub file_size: u64,
    pub sha256: String,
    pub format: BookFormat,
}

/// Summary returned after downloading an entire manga volume with zero duplicates.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeDownloadOutcome {
    pub output_path: String,
    pub chapters_downloaded: usize,
    pub chapters_skipped: usize,
    pub total_bytes: u64,
}

/// Manages Folio's local library index, favorites, settings, cover cache, and download folder.
#[derive(Debug, Clone)]
pub struct LibraryStore {
    data_dir: PathBuf,
    default_download_dir: PathBuf,
}

impl LibraryStore {
    pub fn new(data_dir: PathBuf, default_download_dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&data_dir)?;
        fs::create_dir_all(data_dir.join("cache").join("covers"))?;
        fs::create_dir_all(&default_download_dir)?;
        Ok(Self {
            data_dir,
            default_download_dir,
        })
    }

    fn library_path(&self) -> PathBuf {
        self.data_dir.join("library.json")
    }

    fn settings_path(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }

    fn cover_cache_dir(&self) -> PathBuf {
        self.data_dir.join("cache").join("covers")
    }

    pub fn load_settings(&self) -> Result<Settings> {
        let path = self.settings_path();
        if !path.exists() {
            let mut defaults = Settings::default();
            defaults.download_dir = self.default_download_dir.to_string_lossy().into_owned();
            return Ok(defaults);
        }
        let raw = fs::read_to_string(path)?;
        let mut settings: Settings = serde_json::from_str(&raw)?;
        if settings.download_dir.trim().is_empty() {
            settings.download_dir = self.default_download_dir.to_string_lossy().into_owned();
        }
        Ok(settings)
    }

    pub fn save_settings(&self, settings: &Settings) -> Result<()> {
        let json = serde_json::to_string_pretty(settings)?;
        fs::write(self.settings_path(), json)?;
        Ok(())
    }

    pub fn set_download_dir(&self, new_dir: String) -> Result<Settings> {
        let mut settings = self.load_settings()?;
        settings.download_dir = new_dir;
        self.save_settings(&settings)?;
        Ok(settings)
    }

    pub fn load_entries(&self) -> Result<Vec<LibraryEntry>> {
        let path = self.library_path();
        if !path.exists() {
            return Ok(Vec::new());
        }
        let raw = fs::read_to_string(path)?;
        let entries: Vec<LibraryEntry> = serde_json::from_str(&raw)?;
        Ok(entries)
    }

    pub fn save_entries(&self, entries: &[LibraryEntry]) -> Result<()> {
        let json = serde_json::to_string_pretty(entries)?;
        fs::write(self.library_path(), json)?;
        Ok(())
    }

    pub fn upsert_entry(&self, entry: LibraryEntry) -> Result<Vec<LibraryEntry>> {
        let mut entries = self.load_entries()?;
        if let Some(existing) = entries.iter_mut().find(|e| e.item.id == entry.item.id) {
            *existing = entry;
        } else {
            entries.insert(0, entry);
        }
        self.save_entries(&entries)?;
        Ok(entries)
    }

    pub fn toggle_favorite(&self, item: CatalogItem) -> Result<LibraryEntry> {
        let mut entries = self.load_entries()?;
        if let Some(existing) = entries.iter_mut().find(|e| e.item.id == item.id) {
            existing.favorite = !existing.favorite;
            let updated = existing.clone();
            self.save_entries(&entries)?;
            return Ok(updated);
        }
        let created = LibraryEntry {
            item,
            local_path: None,
            format: None,
            file_size: None,
            sha256: None,
            added_at: Utc::now(),
            last_opened_at: None,
            progress_percent: 0.0,
            last_chapter_id: None,
            last_page: None,
            favorite: true,
        };
        entries.insert(0, created.clone());
        self.save_entries(&entries)?;
        Ok(created)
    }

    pub fn save_progress(
        &self,
        item: CatalogItem,
        progress_percent: f32,
        last_chapter_id: Option<String>,
        last_page: Option<u32>,
    ) -> Result<LibraryEntry> {
        let mut entries = self.load_entries()?;
        let clamped = progress_percent.clamp(0.0, 100.0);
        if let Some(existing) = entries.iter_mut().find(|e| e.item.id == item.id) {
            existing.progress_percent = clamped;
            existing.last_chapter_id = last_chapter_id;
            existing.last_page = last_page;
            existing.last_opened_at = Some(Utc::now());
            let updated = existing.clone();
            self.save_entries(&entries)?;
            return Ok(updated);
        }
        let created = LibraryEntry {
            item,
            local_path: None,
            format: None,
            file_size: None,
            sha256: None,
            added_at: Utc::now(),
            last_opened_at: Some(Utc::now()),
            progress_percent: clamped,
            last_chapter_id,
            last_page,
            favorite: false,
        };
        entries.insert(0, created.clone());
        self.save_entries(&entries)?;
        Ok(created)
    }

    pub fn remove_entry(&self, item_id: &str, delete_file: bool) -> Result<bool> {
        let mut entries = self.load_entries()?;
        let before = entries.len();
        if delete_file
            && let Some(entry) = entries.iter().find(|e| e.item.id == item_id)
            && let Some(path) = &entry.local_path
        {
            let _ = fs::remove_file(path);
        }
        entries.retain(|e| e.item.id != item_id);
        let removed = entries.len() != before;
        if removed {
            self.save_entries(&entries)?;
        }
        Ok(removed)
    }

    pub fn add_opds_feed(&self, name: String, url: String) -> Result<Settings> {
        let mut settings = self.load_settings()?;
        let id = format!("opds-{}", Utc::now().timestamp_millis());
        settings.opds_feeds.push(OpdsFeed {
            id,
            name: name.trim().to_string(),
            url: url.trim().to_string(),
            enabled: true,
        });
        self.save_settings(&settings)?;
        Ok(settings)
    }

    pub fn remove_opds_feed(&self, feed_id: &str) -> Result<Settings> {
        let mut settings = self.load_settings()?;
        settings.opds_feeds.retain(|f| f.id != feed_id);
        self.save_settings(&settings)?;
        Ok(settings)
    }

    pub fn resolve_download_dir(&self, custom_dir: Option<&str>) -> Result<PathBuf> {
        let dir = if let Some(custom) = custom_dir.filter(|s| !s.trim().is_empty()) {
            PathBuf::from(custom)
        } else {
            let settings = self.load_settings()?;
            if settings.download_dir.trim().is_empty() {
                self.default_download_dir.clone()
            } else {
                PathBuf::from(settings.download_dir)
            }
        };
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    fn resolve_target_dir(&self, kind: MediaKind, custom_dir: Option<&str>) -> Result<PathBuf> {
        let base = self.resolve_download_dir(custom_dir)?;
        let settings = self.load_settings().unwrap_or_default();
        if !settings.organize_subfolders {
            return Ok(base);
        }
        let sub = match kind {
            MediaKind::Book => "Books",
            MediaKind::Paper => "Papers",
            MediaKind::Manga => "Manga",
        };
        let target = base.join(sub);
        fs::create_dir_all(&target)?;
        Ok(target)
    }

    /// Fetches and caches a remote cover image on disk with zero Referer headers,
    /// validating that the bytes are a genuine image (not a 1x1 blank placeholder).
    pub async fn fetch_or_cache_cover(&self, client: &Client, url: &str) -> Result<(Vec<u8>, String)> {
        let mut hasher = Sha256::new();
        hasher.update(url.as_bytes());
        let key = hex::encode(hasher.finalize());
        let cache_dir = self.cover_cache_dir();
        let data_path = cache_dir.join(format!("{key}.bin"));
        let mime_path = cache_dir.join(format!("{key}.mime"));

        if data_path.exists()
            && let Ok(bytes) = fs::read(&data_path)
            && bytes.len() >= 256
        {
            let mime = fs::read_to_string(&mime_path)
                .unwrap_or_else(|_| "image/jpeg".to_string());
            return Ok((bytes, mime));
        }

        let resp = client.get(url).send().await?;
        if !resp.status().is_success() {
            return Err(LibraryError::Message(format!(
                "Cover HTTP {}",
                resp.status()
            )));
        }

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("image/jpeg")
            .to_string();

        if !content_type.starts_with("image/") {
            return Err(LibraryError::Message(format!(
                "Non-image cover content-type: {content_type}"
            )));
        }

        let bytes = resp.bytes().await?.to_vec();
        // Reject tiny 1x1 blank placeholder images returned by some book cover services.
        if bytes.len() < 256 {
            return Err(LibraryError::Message("Placeholder cover rejected".into()));
        }

        let _ = fs::create_dir_all(&cache_dir);
        let _ = fs::write(&data_path, &bytes);
        let _ = fs::write(&mime_path, &content_type);

        Ok((bytes, content_type))
    }

    /// Streams a book or paper file to disk, computing SHA-256 and emitting progress updates.
    pub async fn download_file<F>(
        &self,
        client: &Client,
        item: &CatalogItem,
        format: BookFormat,
        url: &str,
        custom_dir: Option<&str>,
        mut on_progress: F,
    ) -> Result<DownloadOutcome>
    where
        F: FnMut(DownloadProgress),
    {
        let dir = self.resolve_target_dir(item.kind, custom_dir)?;
        let stem = sanitize_filename(&item.title);
        let dest = unique_file_path(&dir, &stem, format.extension());

        let resp = client.get(url).send().await?;
        if !resp.status().is_success() {
            return Err(LibraryError::Message(format!(
                "Download failed with HTTP {}",
                resp.status()
            )));
        }

        let total_bytes = resp.content_length();
        let mut file = File::create(&dest)?;
        let mut hasher = Sha256::new();
        let mut bytes_received: u64 = 0;
        let task_id = format!("{}:{}", item.id, format.extension());

        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            file.write_all(&chunk)?;
            hasher.update(&chunk);
            bytes_received += chunk.len() as u64;

            let percent = total_bytes
                .filter(|&t| t > 0)
                .map(|t| ((bytes_received as f64 / t as f64) * 100.0).min(100.0) as f32)
                .unwrap_or(0.0);

            on_progress(DownloadProgress {
                task_id: task_id.clone(),
                title: item.title.clone(),
                detail: Some(format!(
                    "{} · {}",
                    format.badge(),
                    fl_core::format_bytes(bytes_received)
                )),
                bytes_received,
                total_bytes,
                percent,
                status: "downloading".into(),
            });
        }
        file.flush()?;

        let sha256 = hex::encode(hasher.finalize());
        let outcome = DownloadOutcome {
            local_path: dest.to_string_lossy().into_owned(),
            file_size: bytes_received,
            sha256: sha256.clone(),
            format,
        };

        let existing_fav = self
            .load_entries()?
            .into_iter()
            .find(|e| e.item.id == item.id)
            .map(|e| e.favorite)
            .unwrap_or(false);

        self.upsert_entry(LibraryEntry {
            item: item.clone(),
            local_path: Some(outcome.local_path.clone()),
            format: Some(format),
            file_size: Some(bytes_received),
            sha256: Some(sha256),
            added_at: Utc::now(),
            last_opened_at: None,
            progress_percent: 0.0,
            last_chapter_id: None,
            last_page: None,
            favorite: existing_fav,
        })?;

        on_progress(DownloadProgress {
            task_id,
            title: item.title.clone(),
            detail: Some(outcome.local_path.clone()),
            bytes_received,
            total_bytes: Some(bytes_received),
            percent: 100.0,
            status: "completed".into(),
        });

        Ok(outcome)
    }

    /// Concurrently downloads up to 6 manga pages at a time, preserving exact page ordering.
    async fn fetch_pages_concurrent<F>(
        client: &Client,
        page_urls: &[String],
        prefix: &str,
        mut on_page: F,
    ) -> Result<Vec<(String, Vec<u8>)>>
    where
        F: FnMut(usize, usize),
    {
        let total = page_urls.len();
        let indexed: Vec<(usize, String)> = page_urls
            .iter()
            .enumerate()
            .map(|(i, u)| (i, u.clone()))
            .collect();

        let mut results: Vec<(usize, String, Vec<u8>)> = Vec::with_capacity(total);
        let mut completed = 0usize;

        let mut st = stream::iter(indexed.into_iter().map(|(idx, url)| {
            let http = client.clone();
            let pref = prefix.to_string();
            async move {
                let resp = http.get(&url).send().await?;
                if !resp.status().is_success() {
                    return Err(LibraryError::Message(format!(
                        "Page {} failed with HTTP {}",
                        idx + 1,
                        resp.status()
                    )));
                }
                let ext = url
                    .split('?')
                    .next()
                    .unwrap_or(&url)
                    .rsplit('.')
                    .next()
                    .filter(|e| matches!(*e, "jpg" | "jpeg" | "png" | "webp"))
                    .unwrap_or("jpg");
                let bytes = resp.bytes().await?.to_vec();
                let name = if pref.is_empty() {
                    format!("{:03}.{ext}", idx + 1)
                } else {
                    format!("{pref}_{:03}.{ext}", idx + 1)
                };
                Ok::<(usize, String, Vec<u8>), LibraryError>((idx, name, bytes))
            }
        }))
        .buffer_unordered(6);

        while let Some(page_res) = st.next().await {
            let entry = page_res?;
            completed += 1;
            on_page(completed, total);
            results.push(entry);
        }

        results.sort_by_key(|(idx, _, _)| *idx);
        Ok(results.into_iter().map(|(_, name, data)| (name, data)).collect())
    }

    /// Packages a single manga chapter into a `.cbz` archive inside `<Manga>/<Series>/Volume <V>/`.
    pub async fn download_chapter_cbz<F>(
        &self,
        client: &Client,
        item: &CatalogItem,
        chapter: &Chapter,
        page_urls: &[String],
        custom_dir: Option<&str>,
        mut on_progress: F,
    ) -> Result<DownloadOutcome>
    where
        F: FnMut(DownloadProgress),
    {
        if page_urls.is_empty() {
            return Err(LibraryError::Message("Chapter has no downloadable pages".into()));
        }

        let manga_root = self.resolve_target_dir(MediaKind::Manga, custom_dir)?;
        let series_dir = manga_root.join(sanitize_filename(&item.title));
        let vol_folder = chapter
            .volume
            .as_deref()
            .and_then(|v| normalize_number_key(Some(v)))
            .map(|v| format!("Volume {v}"))
            .unwrap_or_else(|| "Standalone".to_string());
        let dest_dir = series_dir.join(vol_folder);
        fs::create_dir_all(&dest_dir)?;

        let ch_stem = chapter_filename_stem(chapter);
        let dest = dest_dir.join(format!("{ch_stem}.cbz"));
        let task_id = format!("cbz:{}", chapter.id);

        let pages_data = Self::fetch_pages_concurrent(client, page_urls, "", |done, total| {
            on_progress(DownloadProgress {
                task_id: task_id.clone(),
                title: format!("{} — {ch_stem}", item.title),
                detail: Some(format!("Page {done}/{total}")),
                bytes_received: done as u64,
                total_bytes: Some(total as u64),
                percent: ((done as f32 / total.max(1) as f32) * 100.0).min(99.0),
                status: "downloading".into(),
            });
        })
        .await?;

        let (file_size, sha256) = write_cbz_archive(&dest, &pages_data)?;

        let outcome = DownloadOutcome {
            local_path: dest.to_string_lossy().into_owned(),
            file_size,
            sha256: sha256.clone(),
            format: BookFormat::Cbz,
        };

        let existing_fav = self
            .load_entries()?
            .into_iter()
            .find(|e| e.item.id == item.id)
            .map(|e| e.favorite)
            .unwrap_or(false);

        self.upsert_entry(LibraryEntry {
            item: item.clone(),
            local_path: Some(outcome.local_path.clone()),
            format: Some(BookFormat::Cbz),
            file_size: Some(file_size),
            sha256: Some(sha256),
            added_at: Utc::now(),
            last_opened_at: None,
            progress_percent: 0.0,
            last_chapter_id: Some(chapter.id.clone()),
            last_page: Some(1),
            favorite: existing_fav,
        })?;

        on_progress(DownloadProgress {
            task_id,
            title: format!("{} — {ch_stem}", item.title),
            detail: Some(outcome.local_path.clone()),
            bytes_received: file_size,
            total_bytes: Some(file_size),
            percent: 100.0,
            status: "completed".into(),
        });

        Ok(outcome)
    }

    /// Downloads ALL chapters of a volume with strict zero-duplicate enforcement.
    ///
    /// - Deduplicates input chapters via `fl_core::deduplicate_chapters` before downloading.
    /// - Skips external-only 0-page links.
    /// - In `"folder"` mode: writes each chapter as a clean `.cbz` inside `<Series>/Volume <V>/`
    ///   and skips chapters already saved on disk (idempotent, zero duplicates).
    /// - In `"single-cbz"` mode: merges every canonical chapter's pages in story order into
    ///   one clean `<Series> - Volume <V>.cbz` archive.
    pub async fn download_volume<P, Fut, F>(
        &self,
        client: &Client,
        item: &CatalogItem,
        volume_label: &str,
        chapters: Vec<Chapter>,
        mode: &str,
        custom_dir: Option<&str>,
        mut resolve_pages: P,
        mut on_progress: F,
    ) -> Result<VolumeDownloadOutcome>
    where
        P: FnMut(String) -> Fut + Send,
        Fut: std::future::Future<Output = std::result::Result<Vec<String>, String>> + Send,
        F: FnMut(DownloadProgress) + Send,
    {
        // Hard invariant: deduplicate chapters and remove unreadable external-only links.
        let mut unique_chapters: Vec<Chapter> = deduplicate_chapters(chapters)
            .into_iter()
            .filter(|c| !c.is_external)
            .collect();

        // Secondary guard: ensure unique canonical chapter keys
        let mut seen_keys = HashSet::new();
        unique_chapters.retain(|c| {
            let key = normalize_number_key(c.chapter.as_deref())
                .unwrap_or_else(|| c.id.clone());
            seen_keys.insert(key)
        });

        if unique_chapters.is_empty() {
            return Err(LibraryError::Message(
                "No downloadable MangaDex chapters found in this volume.".into(),
            ));
        }

        let manga_root = self.resolve_target_dir(MediaKind::Manga, custom_dir)?;
        let series_name = sanitize_filename(&item.title);
        let series_dir = manga_root.join(&series_name);
        let clean_vol = sanitize_filename(volume_label);
        let vol_dir = series_dir.join(&clean_vol);
        fs::create_dir_all(&vol_dir)?;

        let task_id = format!("vol:{}:{clean_vol}", item.id);
        let total_chapters = unique_chapters.len();
        let mut chapters_downloaded = 0usize;
        let mut chapters_skipped = 0usize;
        let mut total_bytes = 0u64;

        let output_path = if mode == "single-cbz" {
            let mut merged_pages: Vec<(String, Vec<u8>)> = Vec::new();
            for (idx, ch) in unique_chapters.iter().enumerate() {
                let ch_tag = format!("Ch{:04}", idx + 1);
                let ch_label = ch.chapter.as_deref().unwrap_or("?");
                on_progress(DownloadProgress {
                    task_id: task_id.clone(),
                    title: format!("{} — {volume_label}", item.title),
                    detail: Some(format!(
                        "Fetching Ch. {ch_label} ({}/{total_chapters})",
                        idx + 1
                    )),
                    bytes_received: idx as u64,
                    total_bytes: Some(total_chapters as u64),
                    percent: ((idx as f32 / total_chapters as f32) * 95.0).min(95.0),
                    status: "downloading".into(),
                });

                let urls = resolve_pages(ch.id.clone())
                    .await
                    .map_err(LibraryError::Message)?;
                if urls.is_empty() {
                    chapters_skipped += 1;
                    continue;
                }
                let mut pages =
                    Self::fetch_pages_concurrent(client, &urls, &ch_tag, |done, p_total| {
                        let base_pct = (idx as f32 / total_chapters as f32) * 95.0;
                        let step_pct = (done as f32 / p_total.max(1) as f32)
                            * (95.0 / total_chapters as f32);
                        on_progress(DownloadProgress {
                            task_id: task_id.clone(),
                            title: format!("{} — {volume_label}", item.title),
                            detail: Some(format!(
                                "Ch. {ch_label} ({}/{total_chapters}) · Page {done}/{p_total}",
                                idx + 1
                            )),
                            bytes_received: done as u64,
                            total_bytes: Some(p_total as u64),
                            percent: (base_pct + step_pct).min(98.0),
                            status: "downloading".into(),
                        });
                    })
                    .await?;
                merged_pages.append(&mut pages);
                chapters_downloaded += 1;
            }

            if merged_pages.is_empty() {
                return Err(LibraryError::Message("No pages downloaded for volume".into()));
            }
            let archive_path = series_dir.join(format!("{series_name} - {clean_vol}.cbz"));
            let (sz, sha) = write_cbz_archive(&archive_path, &merged_pages)?;
            total_bytes = sz;

            let existing_fav = self
                .load_entries()?
                .into_iter()
                .find(|e| e.item.id == item.id)
                .map(|e| e.favorite)
                .unwrap_or(false);
            self.upsert_entry(LibraryEntry {
                item: item.clone(),
                local_path: Some(archive_path.to_string_lossy().into_owned()),
                format: Some(BookFormat::Cbz),
                file_size: Some(sz),
                sha256: Some(sha),
                added_at: Utc::now(),
                last_opened_at: None,
                progress_percent: 0.0,
                last_chapter_id: unique_chapters.first().map(|c| c.id.clone()),
                last_page: Some(1),
                favorite: existing_fav,
            })?;
            archive_path.to_string_lossy().into_owned()
        } else {
            // Per-chapter CBZ files neatly organized inside `<Series>/<Volume X>/`
            for (idx, ch) in unique_chapters.iter().enumerate() {
                let stem = chapter_filename_stem(ch);
                let dest = vol_dir.join(format!("{stem}.cbz"));
                let ch_label = ch.chapter.as_deref().unwrap_or("?");

                // Skip if already downloaded on disk -> idempotent, zero duplicates!
                if dest.exists()
                    && let Ok(meta) = fs::metadata(&dest)
                    && meta.len() > 256
                {
                    chapters_skipped += 1;
                    total_bytes += meta.len();
                    continue;
                }

                let urls = resolve_pages(ch.id.clone())
                    .await
                    .map_err(LibraryError::Message)?;
                if urls.is_empty() {
                    chapters_skipped += 1;
                    continue;
                }

                let pages = Self::fetch_pages_concurrent(client, &urls, "", |done, p_total| {
                    let base_pct = (idx as f32 / total_chapters as f32) * 100.0;
                    let step_pct = (done as f32 / p_total.max(1) as f32)
                        * (100.0 / total_chapters as f32);
                    on_progress(DownloadProgress {
                        task_id: task_id.clone(),
                        title: format!("{} — {volume_label}", item.title),
                        detail: Some(format!(
                            "Ch. {ch_label} ({}/{total_chapters}) · Page {done}/{p_total}",
                            idx + 1
                        )),
                        bytes_received: done as u64,
                        total_bytes: Some(p_total as u64),
                        percent: (base_pct + step_pct).min(99.0),
                        status: "downloading".into(),
                    });
                })
                .await?;

                let (sz, _sha) = write_cbz_archive(&dest, &pages)?;
                total_bytes += sz;
                chapters_downloaded += 1;
            }

            let existing_fav = self
                .load_entries()?
                .into_iter()
                .find(|e| e.item.id == item.id)
                .map(|e| e.favorite)
                .unwrap_or(false);
            self.upsert_entry(LibraryEntry {
                item: item.clone(),
                local_path: Some(vol_dir.to_string_lossy().into_owned()),
                format: Some(BookFormat::Cbz),
                file_size: Some(total_bytes),
                sha256: None,
                added_at: Utc::now(),
                last_opened_at: None,
                progress_percent: 0.0,
                last_chapter_id: unique_chapters.first().map(|c| c.id.clone()),
                last_page: Some(1),
                favorite: existing_fav,
            })?;
            vol_dir.to_string_lossy().into_owned()
        };

        on_progress(DownloadProgress {
            task_id,
            title: format!("{} — {volume_label}", item.title),
            detail: Some(format!(
                "{chapters_downloaded} chapters saved{} · {}",
                if chapters_skipped > 0 {
                    format!(", {chapters_skipped} already present")
                } else {
                    String::new()
                },
                fl_core::format_bytes(total_bytes)
            )),
            bytes_received: total_bytes,
            total_bytes: Some(total_bytes),
            percent: 100.0,
            status: "completed".into(),
        });

        Ok(VolumeDownloadOutcome {
            output_path,
            chapters_downloaded,
            chapters_skipped,
            total_bytes,
        })
    }
}

/// Deterministic zero-padded chapter filename stem so chapters sort cleanly in Explorer.
pub fn chapter_filename_stem(ch: &Chapter) -> String {
    let num_part = match ch.chapter.as_deref() {
        Some(raw) => {
            if let Ok(n) = raw.trim().parse::<f64>() {
                if n.fract().abs() < 1e-6 {
                    format!("Ch. {:03}", n.round() as i64)
                } else {
                    let whole = n.trunc() as i64;
                    let frac = format!("{:.2}", n.fract().abs());
                    let frac_digits = frac.trim_start_matches("0.").trim_end_matches('0');
                    format!("Ch. {whole:03}.{frac_digits}")
                }
            } else {
                format!("Ch. {}", sanitize_filename(raw))
            }
        }
        None => "Oneshot".to_string(),
    };

    if let Some(title) = ch.title.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
        sanitize_filename(&format!("{num_part} - {title}"))
    } else {
        num_part
    }
}

/// Writes an in-memory sequence of `(filename, bytes)` pages into a `.cbz` ZIP file.
pub fn write_cbz_archive(dest: &Path, pages: &[(String, Vec<u8>)]) -> Result<(u64, String)> {
    let file = File::create(dest)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);

    for (name, bytes) in pages {
        zip.start_file(name, options)?;
        zip.write_all(bytes)?;
    }
    zip.finish()?;

    let raw = fs::read(dest)?;
    let mut hasher = Sha256::new();
    hasher.update(&raw);
    Ok((raw.len() as u64, hex::encode(hasher.finalize())))
}

fn unique_file_path(dir: &Path, stem: &str, ext: &str) -> PathBuf {
    let candidate = dir.join(format!("{stem}.{ext}"));
    if !candidate.exists() {
        return candidate;
    }
    for n in 2..1000 {
        let numbered = dir.join(format!("{stem} ({n}).{ext}"));
        if !numbered.exists() {
            return numbered;
        }
    }
    dir.join(format!("{stem}-{}.{ext}", Utc::now().timestamp()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use fl_core::{MediaKind, SourceId};

    fn test_item(id: &str) -> CatalogItem {
        CatalogItem {
            id: id.into(),
            source: SourceId::Gutenberg,
            kind: MediaKind::Book,
            title: "The Time Machine".into(),
            subtitle: None,
            authors: vec!["H. G. Wells".into()],
            year: Some(1895),
            language: Some("en".into()),
            description: None,
            cover_url: None,
            source_url: None,
            tags: vec!["Sci-Fi".into()],
            rating: None,
            downloads: Some(12000),
            status: Some("Public Domain".into()),
            isbn: None,
            formats: vec![],
            chapter_count: None,
        }
    }

    #[test]
    fn persists_favorites_progress_and_opds() {
        let root = std::env::temp_dir().join(format!(
            "folio-test-{}",
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let store = LibraryStore::new(root.join("data"), root.join("downloads")).unwrap();

        let fav = store.toggle_favorite(test_item("gutenberg:35")).unwrap();
        assert!(fav.favorite);

        let updated = store
            .save_progress(test_item("gutenberg:35"), 42.5, None, Some(18))
            .unwrap();
        assert_eq!(updated.progress_percent, 42.5);
        assert_eq!(updated.last_page, Some(18));

        let settings = store
            .add_opds_feed("Local Calibre".into(), "http://127.0.0.1:8080/opds".into())
            .unwrap();
        assert_eq!(settings.opds_feeds.len(), 1);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn formats_zero_padded_chapter_filenames() {
        let ch = Chapter {
            id: "1".into(),
            manga_id: "m".into(),
            source: SourceId::MangaDex,
            volume: Some("1".into()),
            chapter: Some("7.5".into()),
            title: Some("Extra: Side Story?".into()),
            language: "en".into(),
            scanlation_group: None,
            pages: 10,
            published_at: None,
            external_url: None,
            alt_count: 0,
            is_external: false,
        };
        assert_eq!(chapter_filename_stem(&ch), "Ch. 007.5 - Extra Side Story");
    }

    #[test]
    fn packages_valid_cbz_archive() {
        let root = std::env::temp_dir().join(format!(
            "folio-cbz-{}",
            Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        fs::create_dir_all(&root).unwrap();
        let dest = root.join("chapter-01.cbz");
        let (size, sha) = write_cbz_archive(
            &dest,
            &[
                ("001.jpg".into(), b"fake-jpeg-1".to_vec()),
                ("002.jpg".into(), b"fake-jpeg-2".to_vec()),
            ],
        )
        .unwrap();
        assert!(size > 0);
        assert_eq!(sha.len(), 64);
        assert!(dest.exists());

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn download_volume_future_is_send() {
        fn assert_send<F: std::future::Future + Send>(_: &F) {}
        let root = std::env::temp_dir().join("folio-send-check");
        let store = LibraryStore::new(root.join("data"), root.join("downloads")).unwrap();
        let client = Client::new();
        let item = test_item("gutenberg:1");
        let fut = store.download_volume(
            &client,
            &item,
            "Volume 1",
            vec![],
            "folder",
            None,
            |_ch_id: String| async move { Ok(vec![]) },
            |_| {},
        );
        assert_send(&fut);
        let _ = fs::remove_dir_all(&root);
    }
}
