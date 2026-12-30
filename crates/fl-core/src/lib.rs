//! Core domain types, sorting/deduplication rules, filename sanitization,
//! reading-progress math, and JSON-Lines CLI envelopes for Folio.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// High-level media category displayed in the library and discovery filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MediaKind {
    Book,
    Manga,
    Paper,
}

/// Supported open-access and public catalog sources.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SourceId {
    Gutenberg,
    OpenLibrary,
    InternetArchive,
    StandardEbooks,
    Arxiv,
    MangaDex,
    Opds,
}

impl SourceId {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Gutenberg => "Project Gutenberg",
            Self::OpenLibrary => "Open Library",
            Self::InternetArchive => "Internet Archive",
            Self::StandardEbooks => "Standard Ebooks",
            Self::Arxiv => "arXiv",
            Self::MangaDex => "MangaDex",
            Self::Opds => "Custom OPDS",
        }
    }

    pub fn all_builtin() -> &'static [SourceId] {
        &[
            Self::Gutenberg,
            Self::OpenLibrary,
            Self::InternetArchive,
            Self::StandardEbooks,
            Self::Arxiv,
            Self::MangaDex,
        ]
    }
}

/// Downloadable or readable format tag.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BookFormat {
    Epub,
    Pdf,
    Cbz,
    Txt,
    Html,
    Mobi,
    Web,
}

impl BookFormat {
    pub fn extension(self) -> &'static str {
        match self {
            Self::Epub => "epub",
            Self::Pdf => "pdf",
            Self::Cbz => "cbz",
            Self::Txt => "txt",
            Self::Html => "html",
            Self::Mobi => "mobi",
            Self::Web => "url",
        }
    }

    pub fn badge(self) -> &'static str {
        match self {
            Self::Epub => "EPUB",
            Self::Pdf => "PDF",
            Self::Cbz => "CBZ",
            Self::Txt => "TXT",
            Self::Html => "HTML",
            Self::Mobi => "KINDLE",
            Self::Web => "WEB",
        }
    }

    /// Priority when choosing the best default download format for a book.
    pub fn priority(self) -> u8 {
        match self {
            Self::Epub => 0,
            Self::Pdf => 1,
            Self::Cbz => 2,
            Self::Html => 3,
            Self::Txt => 4,
            Self::Mobi => 5,
            Self::Web => 6,
        }
    }
}

/// A single downloadable or readable link attached to a catalog item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatLink {
    pub format: BookFormat,
    pub label: String,
    pub url: String,
    pub mime_type: Option<String>,
    pub size_bytes: Option<u64>,
}

/// Unified metadata record returned by every source provider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogItem {
    pub id: String,
    pub source: SourceId,
    pub kind: MediaKind,
    pub title: String,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub year: Option<i32>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub cover_url: Option<String>,
    pub source_url: Option<String>,
    pub tags: Vec<String>,
    pub rating: Option<f32>,
    pub downloads: Option<u64>,
    pub status: Option<String>,
    pub isbn: Option<String>,
    pub formats: Vec<FormatLink>,
    pub chapter_count: Option<u32>,
}

impl CatalogItem {
    /// Returns the preferred direct download format (EPUB > PDF > CBZ > HTML > TXT > MOBI).
    pub fn preferred_format(&self) -> Option<&FormatLink> {
        self.formats
            .iter()
            .filter(|f| f.format != BookFormat::Web)
            .min_by_key(|f| f.format.priority())
    }
}

/// A single manga chapter entry (MangaDex or compatible serial provider).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Chapter {
    pub id: String,
    pub manga_id: String,
    pub source: SourceId,
    pub volume: Option<String>,
    pub chapter: Option<String>,
    pub title: Option<String>,
    pub language: String,
    pub scanlation_group: Option<String>,
    pub pages: u32,
    pub published_at: Option<String>,
    pub external_url: Option<String>,
}

/// Resolved page URLs for reading or packaging a manga chapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChapterPages {
    pub chapter_id: String,
    pub base_url: String,
    pub hash: String,
    pub pages: Vec<String>,
    pub data_saver_pages: Vec<String>,
}

/// Ordering options for discovery and library grids.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SortOrder {
    #[default]
    Relevance,
    Popular,
    Recent,
    TitleAsc,
    YearDesc,
}

/// Search parameters shared between UI, IPC, and `--cli`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchQuery {
    pub q: String,
    pub kind: Option<MediaKind>,
    pub sources: Vec<SourceId>,
    #[serde(default)]
    pub sort: SortOrder,
    pub language: Option<String>,
    #[serde(default = "default_page")]
    pub page: u32,
    #[serde(default = "default_limit")]
    pub limit: u32,
}

fn default_page() -> u32 {
    1
}

fn default_limit() -> u32 {
    24
}

/// Aggregated search response from one or more providers.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchResult {
    pub items: Vec<CatalogItem>,
    pub total: usize,
    pub page: u32,
    pub has_more: bool,
    pub warnings: Vec<String>,
}

/// A book or manga saved in the local Folio library.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryEntry {
    pub item: CatalogItem,
    pub local_path: Option<String>,
    pub format: Option<BookFormat>,
    pub file_size: Option<u64>,
    pub sha256: Option<String>,
    pub added_at: DateTime<Utc>,
    pub last_opened_at: Option<DateTime<Utc>>,
    pub progress_percent: f32,
    pub last_chapter_id: Option<String>,
    pub last_page: Option<u32>,
    pub favorite: bool,
}

/// A user-configured OPDS 1.2/2.0 catalog feed (Calibre, Kavita, Komga, Standard Ebooks, etc.).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpdsFeed {
    pub id: String,
    pub name: String,
    pub url: String,
    pub enabled: bool,
}

/// Application preferences persisted locally.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub design: String,
    pub accent: String,
    pub download_dir: String,
    pub manga_lang: String,
    pub data_saver: bool,
    pub reader_mode: String,
    pub reader_rtl: bool,
    pub enabled_sources: Vec<SourceId>,
    pub opds_feeds: Vec<OpdsFeed>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            design: "glass".into(),
            accent: "cyan".into(),
            download_dir: String::new(),
            manga_lang: "en".into(),
            data_saver: false,
            reader_mode: "single".into(),
            reader_rtl: true,
            enabled_sources: SourceId::all_builtin().to_vec(),
            opds_feeds: Vec::new(),
        }
    }
}

/// Structured progress event emitted by downloads and `--cli`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub task_id: String,
    pub title: String,
    pub bytes_received: u64,
    pub total_bytes: Option<u64>,
    pub percent: f32,
    pub status: String,
}

/// Convert any book or chapter title into a safe cross-platform filename stem.
pub fn sanitize_filename(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut prev_space = false;

    for ch in input.chars() {
        let is_forbidden = matches!(
            ch,
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' | '\0'..='\x1f'
        );
        if is_forbidden {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else if ch.is_whitespace() {
            if !prev_space && !out.is_empty() {
                out.push(' ');
                prev_space = true;
            }
        } else {
            out.push(ch);
            prev_space = false;
        }
    }

    let trimmed = out.trim().trim_matches('.');
    let limited: String = trimmed.chars().take(120).collect();
    let final_name = limited.trim().trim_matches('.');
    if final_name.is_empty() {
        "untitled".to_string()
    } else {
        final_name.to_string()
    }
}

/// Human-readable byte size string (e.g., `1.4 MB`).
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// Compute clamped reading progress percentage in `[0.0, 100.0]`.
pub fn reading_progress_percent(current_page: u32, total_pages: u32) -> f32 {
    if total_pages == 0 {
        return 0.0;
    }
    let ratio = (current_page.min(total_pages) as f32 / total_pages as f32) * 100.0;
    (ratio * 10.0).round() / 10.0
}

/// Deduplicate items by `(source, id)` and sort according to `SortOrder`.
pub fn deduplicate_and_sort(items: Vec<CatalogItem>, sort: SortOrder) -> Vec<CatalogItem> {
    let mut seen = HashSet::new();
    let mut unique: Vec<CatalogItem> = items
        .into_iter()
        .filter(|item| seen.insert((item.source, item.id.clone())))
        .collect();

    match sort {
        SortOrder::Relevance => {}
        SortOrder::Popular => {
            unique.sort_by(|a, b| b.downloads.unwrap_or(0).cmp(&a.downloads.unwrap_or(0)));
        }
        SortOrder::Recent => {
            unique.sort_by(|a, b| b.year.unwrap_or(i32::MIN).cmp(&a.year.unwrap_or(i32::MIN)));
        }
        SortOrder::TitleAsc => {
            unique.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        }
        SortOrder::YearDesc => {
            unique.sort_by(|a, b| b.year.unwrap_or(i32::MIN).cmp(&a.year.unwrap_or(i32::MIN)));
        }
    }

    unique
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item(id: &str, title: &str, downloads: Option<u64>, year: Option<i32>) -> CatalogItem {
        CatalogItem {
            id: id.into(),
            source: SourceId::Gutenberg,
            kind: MediaKind::Book,
            title: title.into(),
            subtitle: None,
            authors: vec!["Author".into()],
            year,
            language: Some("en".into()),
            description: None,
            cover_url: None,
            source_url: None,
            tags: vec![],
            rating: None,
            downloads,
            status: None,
            isbn: None,
            formats: vec![
                FormatLink {
                    format: BookFormat::Txt,
                    label: "Plain Text".into(),
                    url: "https://example.org/book.txt".into(),
                    mime_type: Some("text/plain".into()),
                    size_bytes: None,
                },
                FormatLink {
                    format: BookFormat::Epub,
                    label: "EPUB".into(),
                    url: "https://example.org/book.epub".into(),
                    mime_type: Some("application/epub+zip".into()),
                    size_bytes: None,
                },
            ],
            chapter_count: None,
        }
    }

    #[test]
    fn sanitizes_cross_platform_filenames() {
        assert_eq!(sanitize_filename("Dune: Messiah / Part 1?"), "Dune Messiah Part 1");
        assert_eq!(sanitize_filename("...///..."), "untitled");
        assert_eq!(sanitize_filename("  Clean   Title  "), "Clean Title");
    }

    #[test]
    fn chooses_preferred_format_in_order() {
        let item = sample_item("1", "Moby Dick", Some(500), Some(1851));
        assert_eq!(item.preferred_format().unwrap().format, BookFormat::Epub);
    }

    #[test]
    fn deduplicates_and_sorts_by_popularity_and_title() {
        let a = sample_item("1", "Zebra", Some(10), Some(1920));
        let b = sample_item("2", "Alpha", Some(500), Some(1999));
        let dup = sample_item("1", "Zebra", Some(10), Some(1920));

        let by_pop = deduplicate_and_sort(vec![a.clone(), b.clone(), dup], SortOrder::Popular);
        assert_eq!(by_pop.len(), 2);
        assert_eq!(by_pop[0].id, "2");

        let by_title = deduplicate_and_sort(vec![a, b], SortOrder::TitleAsc);
        assert_eq!(by_title[0].title, "Alpha");
    }

    #[test]
    fn calculates_reading_progress() {
        assert_eq!(reading_progress_percent(0, 0), 0.0);
        assert_eq!(reading_progress_percent(5, 20), 25.0);
        assert_eq!(reading_progress_percent(30, 20), 100.0);
    }

    #[test]
    fn formats_byte_sizes() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.0 MB");
    }
}
