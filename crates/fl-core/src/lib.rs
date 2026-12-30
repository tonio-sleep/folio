//! Core domain types, zero-duplicate manga chapter canonicalization, volume grouping,
//! book reader models, filename sanitization, and sorting rules for Folio.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, HashSet};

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
    #[serde(default)]
    pub alt_count: u32,
    #[serde(default)]
    pub is_external: bool,
}

/// Chapters grouped cleanly by volume with zero duplicates.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeGroup {
    pub volume: String,
    pub label: String,
    pub chapters: Vec<Chapter>,
    pub total_pages: u32,
    pub chapter_range: String,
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

/// A single parsed chapter of an EPUB, HTML, or Plain Text book for the built-in reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookChapter {
    pub title: String,
    pub paragraphs: Vec<String>,
}

/// Full readable book payload returned to the built-in reader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookContent {
    pub title: String,
    pub authors: Vec<String>,
    pub format: BookFormat,
    pub chapters: Vec<BookChapter>,
    pub pdf_url: Option<String>,
    pub source_note: String,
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
    #[serde(default = "default_content_ratings")]
    pub content_ratings: Vec<String>,
}

fn default_page() -> u32 {
    1
}

fn default_limit() -> u32 {
    28
}

pub fn default_content_ratings() -> Vec<String> {
    vec!["safe".into(), "suggestive".into()]
}

/// Progressive batch event emitted as each individual catalog provider responds.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchBatchEvent {
    pub request_id: String,
    pub source: SourceId,
    pub source_name: String,
    pub items: Vec<CatalogItem>,
    pub done_count: usize,
    pub total_sources: usize,
    pub warning: Option<String>,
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

/// Reading lifecycle status for library organization.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReadingStatus {
    #[default]
    Unread,
    Reading,
    Completed,
    PlanToRead,
    OnHold,
}

/// A saved passage or page bookmark inside a book or manga.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bookmark {
    pub id: String,
    pub label: String,
    pub chapter_id: Option<String>,
    pub chapter_index: Option<usize>,
    pub page: Option<u32>,
    pub created_at: DateTime<Utc>,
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
    #[serde(default)]
    pub status: ReadingStatus,
    #[serde(default)]
    pub collections: Vec<String>,
    #[serde(default)]
    pub bookmarks: Vec<Bookmark>,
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
    #[serde(default)]
    pub invert_reader_arrows: bool,
    pub enabled_sources: Vec<SourceId>,
    pub opds_feeds: Vec<OpdsFeed>,
    #[serde(default = "default_volume_mode")]
    pub volume_download_mode: String,
    #[serde(default = "default_true")]
    pub organize_subfolders: bool,
    #[serde(default = "default_true")]
    pub deduplicate_chapters: bool,
    #[serde(default = "default_content_ratings")]
    pub content_ratings: Vec<String>,
}

fn default_volume_mode() -> String {
    "folder".into()
}

fn default_true() -> bool {
    true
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
            reader_rtl: false,
            invert_reader_arrows: false,
            enabled_sources: SourceId::all_builtin().to_vec(),
            opds_feeds: Vec::new(),
            volume_download_mode: default_volume_mode(),
            organize_subfolders: true,
            deduplicate_chapters: true,
            content_ratings: default_content_ratings(),
        }
    }
}

/// Structured progress event emitted by downloads and `--cli`.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub task_id: String,
    pub title: String,
    pub detail: Option<String>,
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

/// Normalizes chapter/volume numbers so `"012"`, `"12.0"`, and `"12"` share one canonical key.
pub fn normalize_number_key(raw: Option<&str>) -> Option<String> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(val) = s.parse::<f64>()
        && val.is_finite()
    {
        if (val.fract()).abs() < 1e-6 {
            return Some(format!("{}", val.round() as i64));
        }
        let formatted = format!("{val:.4}");
        let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
        return Some(trimmed.to_string());
    }
    Some(s.to_lowercase())
}

/// Parse a numeric sort key for chapter/volume labels (`"12.5"` -> `Some(12.5)`).
pub fn parse_sort_number(raw: Option<&str>) -> Option<f64> {
    let s = raw?.trim();
    if s.is_empty() {
        return None;
    }
    s.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn chapter_quality_score(ch: &Chapter) -> (u8, u32, u8, u8, u8, String) {
    let readable = u8::from(ch.pages > 0 && ch.external_url.is_none());
    let has_vol = u8::from(ch.volume.as_deref().is_some_and(|v| !v.trim().is_empty()));
    let has_group = u8::from(ch.scanlation_group.is_some());
    let has_title = u8::from(ch.title.as_deref().is_some_and(|t| !t.trim().is_empty()));
    let published = ch.published_at.clone().unwrap_or_default();
    (readable, ch.pages, has_vol, has_group, has_title, published)
}

/// Collapses duplicate uploads for the same chapter number (across scanlation groups or
/// missing volume tags) into one canonical best chapter with zero duplicates.
pub fn deduplicate_chapters(chapters: Vec<Chapter>) -> Vec<Chapter> {
    let mut buckets: HashMap<String, Vec<Chapter>> = HashMap::new();

    for mut ch in chapters {
        ch.is_external = ch.external_url.is_some() && ch.pages == 0;
        let key = if let Some(num_key) = normalize_number_key(ch.chapter.as_deref()) {
            format!("{}:ch:{num_key}", ch.language.to_lowercase())
        } else {
            // Keep unnumbered oneshots distinct by title/id
            let vol = normalize_number_key(ch.volume.as_deref()).unwrap_or_else(|| "none".into());
            let title_key = ch
                .title
                .as_deref()
                .map(|t| t.trim().to_lowercase())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| ch.id.clone());
            format!("{}:oneshot:{vol}:{title_key}", ch.language.to_lowercase())
        };
        buckets.entry(key).or_default().push(ch);
    }

    let mut canonical: Vec<Chapter> = buckets
        .into_values()
        .filter_map(|mut group| {
            let total = group.len();
            // Inherit volume label if the highest-quality copy omitted it but another copy had it.
            let known_volume = group
                .iter()
                .find_map(|c| c.volume.clone().filter(|v| !v.trim().is_empty()));
            let known_title = group
                .iter()
                .find_map(|c| c.title.clone().filter(|t| !t.trim().is_empty()));

            group.sort_by(|a, b| chapter_quality_score(b).cmp(&chapter_quality_score(a)));
            let mut best = group.into_iter().next()?;
            if best.volume.as_deref().is_none_or(|v| v.trim().is_empty()) {
                best.volume = known_volume;
            }
            if best.title.as_deref().is_none_or(|t| t.trim().is_empty()) {
                best.title = known_title;
            }
            best.alt_count = total.saturating_sub(1) as u32;
            Some(best)
        })
        .collect();

    canonical.sort_by(compare_chapters_asc);
    canonical
}

pub fn compare_chapters_asc(a: &Chapter, b: &Chapter) -> Ordering {
    match (
        parse_sort_number(a.chapter.as_deref()),
        parse_sort_number(b.chapter.as_deref()),
    ) {
        (Some(na), Some(nb)) => na.partial_cmp(&nb).unwrap_or(Ordering::Equal),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => a.id.cmp(&b.id),
    }
}

/// Groups manga chapters by volume (with optional automatic deduplication).
/// Inside each volume, chapters are sorted in reading order (`Ch. 1, 2, 3...`).
pub fn group_chapters_by_volume(chapters: Vec<Chapter>, deduplicate: bool) -> Vec<VolumeGroup> {
    let list = if deduplicate {
        deduplicate_chapters(chapters)
    } else {
        let mut c = chapters;
        c.sort_by(compare_chapters_asc);
        c
    };

    let mut by_vol: BTreeMap<String, Vec<Chapter>> = BTreeMap::new();
    for ch in list {
        let vol_key = normalize_number_key(ch.volume.as_deref())
            .unwrap_or_else(|| "Unassigned".to_string());
        by_vol.entry(vol_key).or_default().push(ch);
    }

    let mut groups: Vec<VolumeGroup> = by_vol
        .into_iter()
        .map(|(vol_key, mut chs)| {
            chs.sort_by(compare_chapters_asc);
            let total_pages: u32 = chs.iter().map(|c| c.pages).sum();
            let first = chs
                .first()
                .and_then(|c| c.chapter.as_deref())
                .unwrap_or("Oneshot");
            let last = chs
                .last()
                .and_then(|c| c.chapter.as_deref())
                .unwrap_or(first);
            let chapter_range = if first == last {
                format!("Ch. {first}")
            } else {
                format!("Ch. {first} – {last}")
            };
            let label = if vol_key == "Unassigned" {
                "Standalone & Latest".to_string()
            } else {
                format!("Volume {vol_key}")
            };
            VolumeGroup {
                volume: vol_key,
                label,
                chapters: chs,
                total_pages,
                chapter_range,
            }
        })
        .collect();

    // Sort volumes ascending numerically (Volume 1, 2, 3...), with Standalone & Latest at the end
    groups.sort_by(|a, b| {
        if a.volume == "Unassigned" && b.volume != "Unassigned" {
            return Ordering::Greater;
        }
        if b.volume == "Unassigned" && a.volume != "Unassigned" {
            return Ordering::Less;
        }
        match (
            parse_sort_number(Some(&a.volume)),
            parse_sort_number(Some(&b.volume)),
        ) {
            (Some(na), Some(nb)) => na.partial_cmp(&nb).unwrap_or(Ordering::Equal),
            _ => a.volume.cmp(&b.volume),
        }
    });

    groups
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

/// Extracts a MangaDex UUID if the user pasted a direct MangaDex title URL or UUID.
pub fn extract_mangadex_uuid(input: &str) -> Option<String> {
    let trimmed = input.trim();
    let candidate = if let Some(rest) = trimmed.split("mangadex.org/title/").nth(1) {
        rest.split(['/', '?', '#']).next()?
    } else if let Some(rest) = trimmed.strip_prefix("mangadex:") {
        rest
    } else {
        trimmed
    };
    let parts: Vec<&str> = candidate.split('-').collect();
    if parts.len() == 5
        && parts[0].len() == 8
        && parts[1].len() == 4
        && parts[2].len() == 4
        && parts[3].len() == 4
        && parts[4].len() == 12
        && candidate.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
    {
        Some(candidate.to_lowercase())
    } else {
        None
    }
}

/// Computes a unified relevance score so exact title matches rank #1 across all sources.
pub fn relevance_score(item: &CatalogItem, query: &str) -> i64 {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return item.downloads.unwrap_or(0) as i64;
    }

    let title = item.title.trim().to_lowercase();
    let subtitle = item
        .subtitle
        .as_deref()
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let mut score: i64 = 0;

    if title == q || subtitle == q {
        score += 10_000;
    } else if title.starts_with(&q) || subtitle.starts_with(&q) {
        score += 4_500;
    } else if title.contains(&q) || subtitle.contains(&q) {
        score += 2_200;
    }

    let tokens: Vec<&str> = q.split_whitespace().filter(|w| w.len() >= 2).collect();
    if !tokens.is_empty() {
        let title_hits = tokens.iter().filter(|t| title.contains(**t)).count();
        if title_hits == tokens.len() {
            score += 1_800;
        } else {
            score += (title_hits as i64) * 350;
        }
        let author_hits = item
            .authors
            .iter()
            .filter(|a| {
                let la = a.to_lowercase();
                la == q || tokens.iter().all(|t| la.contains(*t))
            })
            .count();
        score += (author_hits as i64) * 1_400;
    }

    if item.isbn.as_deref().is_some_and(|i| i.replace('-', "") == q.replace('-', "")) {
        score += 9_000;
    }
    if item.cover_url.is_some() {
        score += 180;
    }
    if item.preferred_format().is_some() {
        score += 140;
    }
    if let Some(dl) = item.downloads
        && dl > 0
    {
        score += ((dl as f64).log10() * 65.0) as i64;
    }
    score
}

/// Deduplicate items by `(source, id)` and sort according to `SortOrder` (with smart relevance ranking).
pub fn deduplicate_and_sort(items: Vec<CatalogItem>, sort: SortOrder) -> Vec<CatalogItem> {
    deduplicate_and_rank(items, sort, "")
}

pub fn deduplicate_and_rank(items: Vec<CatalogItem>, sort: SortOrder, query: &str) -> Vec<CatalogItem> {
    let mut seen = HashSet::new();
    let mut unique: Vec<CatalogItem> = items
        .into_iter()
        .filter(|item| seen.insert((item.source, item.id.clone())))
        .collect();

    match sort {
        SortOrder::Relevance => {
            if !query.trim().is_empty() {
                unique.sort_by(|a, b| relevance_score(b, query).cmp(&relevance_score(a, query)));
            }
        }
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

    fn make_chapter(
        id: &str,
        vol: Option<&str>,
        ch: Option<&str>,
        pages: u32,
        group: Option<&str>,
        ext: Option<&str>,
    ) -> Chapter {
        Chapter {
            id: id.into(),
            manga_id: "mangadex:test".into(),
            source: SourceId::MangaDex,
            volume: vol.map(str::to_string),
            chapter: ch.map(str::to_string),
            title: Some(format!("Chapter {}", ch.unwrap_or("?"))),
            language: "en".into(),
            scanlation_group: group.map(str::to_string),
            pages,
            published_at: Some("2026-01-01T00:00:00Z".into()),
            external_url: ext.map(str::to_string),
            alt_count: 0,
            is_external: false,
        }
    }

    #[test]
    fn deduplicates_chapters_and_prefers_readable_best_upload() {
        let raw = vec![
            // Duplicate external-only 0-page chapter 1
            make_chapter("c1-ext", Some("1"), Some("01"), 0, Some("Official"), Some("https://ext.example")),
            // Full readable chapter 1 without volume tag
            make_chapter("c1-good", None, Some("1"), 24, Some("BestScans"), None),
            // Short duplicate chapter 1
            make_chapter("c1-short", Some("1"), Some("1.0"), 12, Some("QuickScans"), None),
            // Chapter 2
            make_chapter("c2", Some("1"), Some("2"), 20, Some("BestScans"), None),
            // Volume 2 Chapter 3
            make_chapter("c3", Some("2"), Some("3"), 22, Some("BestScans"), None),
        ];

        let deduped = deduplicate_chapters(raw);
        assert_eq!(deduped.len(), 3);
        assert_eq!(deduped[0].id, "c1-good");
        assert_eq!(deduped[0].volume.as_deref(), Some("1")); // inherited volume!
        assert_eq!(deduped[0].alt_count, 2);

        let vols = group_chapters_by_volume(deduped, false);
        assert_eq!(vols.len(), 2);
        assert_eq!(vols[0].label, "Volume 1");
        assert_eq!(vols[0].chapters.len(), 2);
        assert_eq!(vols[0].chapter_range, "Ch. 1 – 2");
        assert_eq!(vols[1].label, "Volume 2");
        assert_eq!(vols[1].chapters.len(), 1);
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

    #[test]
    fn extracts_mangadex_uuid_from_url_and_raw_id() {
        assert_eq!(
            extract_mangadex_uuid("https://mangadex.org/title/a96676e5-8ae2-425e-b549-7f15dd34a6d8/komi-can-t-communicate"),
            Some("a96676e5-8ae2-425e-b549-7f15dd34a6d8".into())
        );
        assert_eq!(
            extract_mangadex_uuid("mangadex:B0B721FF-C388-4486-AA0F-C2B0BB321512"),
            Some("b0b721ff-c388-4486-aa0f-c2b0bb321512".into())
        );
        assert_eq!(extract_mangadex_uuid("frankenstein"), None);
    }

    #[test]
    fn relevance_ranking_puts_exact_title_first() {
        let exact = sample_item("1", "SMELL", Some(10), Some(2020));
        let partial = sample_item("2", "The Sweet Smell of Victory", Some(99_000), Some(2019));
        let ranked = deduplicate_and_rank(vec![partial, exact], SortOrder::Relevance, "smell");
        assert_eq!(ranked[0].id, "1");
    }
}
