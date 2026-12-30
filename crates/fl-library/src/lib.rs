//! Local library index, settings persistence, streaming book downloads with SHA-256
//! checksums, and MangaDex chapter CBZ packaging.

use chrono::Utc;
use fl_core::{
    BookFormat, CatalogItem, Chapter, DownloadProgress, LibraryEntry, OpdsFeed, Settings,
    sanitize_filename,
};
use futures_util::StreamExt;
use reqwest::Client;
use sha2::{Digest, Sha256};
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

/// Metadata returned when a download finishes.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOutcome {
    pub local_path: String,
    pub file_size: u64,
    pub sha256: String,
    pub format: BookFormat,
}

/// Manages Folio's local library index, favorites, settings, and download folder.
#[derive(Debug, Clone)]
pub struct LibraryStore {
    data_dir: PathBuf,
    default_download_dir: PathBuf,
}

impl LibraryStore {
    pub fn new(data_dir: PathBuf, default_download_dir: PathBuf) -> Result<Self> {
        fs::create_dir_all(&data_dir)?;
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

    pub fn resolve_download_dir(&self) -> Result<PathBuf> {
        let settings = self.load_settings()?;
        let dir = if settings.download_dir.trim().is_empty() {
            self.default_download_dir.clone()
        } else {
            PathBuf::from(settings.download_dir)
        };
        fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    /// Streams a book file to disk, computing SHA-256 and emitting progress updates.
    pub async fn download_file<F>(
        &self,
        client: &Client,
        item: &CatalogItem,
        format: BookFormat,
        url: &str,
        mut on_progress: F,
    ) -> Result<DownloadOutcome>
    where
        F: FnMut(DownloadProgress),
    {
        let dir = self.resolve_download_dir()?;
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
            bytes_received,
            total_bytes: Some(bytes_received),
            percent: 100.0,
            status: "completed".into(),
        });

        Ok(outcome)
    }

    /// Packages a list of downloaded manga page URLs into a standard `.cbz` archive.
    pub async fn download_chapter_cbz<F>(
        &self,
        client: &Client,
        item: &CatalogItem,
        chapter: &Chapter,
        page_urls: &[String],
        mut on_progress: F,
    ) -> Result<DownloadOutcome>
    where
        F: FnMut(DownloadProgress),
    {
        if page_urls.is_empty() {
            return Err(LibraryError::Message("Chapter has no downloadable pages".into()));
        }

        let dir = self.resolve_download_dir()?;
        let ch_label = chapter.chapter.as_deref().unwrap_or("oneshot");
        let stem = sanitize_filename(&format!("{} - Ch. {ch_label}", item.title));
        let dest = unique_file_path(&dir, &stem, "cbz");

        let mut pages_data: Vec<(String, Vec<u8>)> = Vec::with_capacity(page_urls.len());
        let total = page_urls.len() as u64;
        let task_id = format!("cbz:{}", chapter.id);

        for (idx, url) in page_urls.iter().enumerate() {
            let resp = client.get(url).send().await?;
            if !resp.status().is_success() {
                return Err(LibraryError::Message(format!(
                    "Page {} failed with HTTP {}",
                    idx + 1,
                    resp.status()
                )));
            }
            let ext = url
                .rsplit('.')
                .next()
                .filter(|e| matches!(*e, "jpg" | "jpeg" | "png" | "webp"))
                .unwrap_or("jpg");
            let bytes = resp.bytes().await?.to_vec();
            pages_data.push((format!("{:03}.{ext}", idx + 1), bytes));

            let done = (idx + 1) as u64;
            on_progress(DownloadProgress {
                task_id: task_id.clone(),
                title: stem.clone(),
                bytes_received: done,
                total_bytes: Some(total),
                percent: ((done as f32 / total as f32) * 100.0).min(100.0),
                status: "downloading".into(),
            });
        }

        let (file_size, sha256) = write_cbz_archive(&dest, &pages_data)?;

        let outcome = DownloadOutcome {
            local_path: dest.to_string_lossy().into_owned(),
            file_size,
            sha256: sha256.clone(),
            format: BookFormat::Cbz,
        };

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
            favorite: false,
        })?;

        on_progress(DownloadProgress {
            task_id,
            title: stem,
            bytes_received: file_size,
            total_bytes: Some(file_size),
            percent: 100.0,
            status: "completed".into(),
        });

        Ok(outcome)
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
        let root = std::env::temp_dir().join(format!("folio-test-{}", Utc::now().timestamp_nanos_opt().unwrap_or(0)));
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
    fn packages_valid_cbz_archive() {
        let root = std::env::temp_dir().join(format!("folio-cbz-{}", Utc::now().timestamp_nanos_opt().unwrap_or(0)));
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
}
