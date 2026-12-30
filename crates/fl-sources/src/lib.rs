//! Unified async catalog client with 5-minute TTL caching, progressive streaming
//! provider batches, paginated MangaDex chapters, and real EPUB/HTML/TXT reading.

pub mod archive;
pub mod arxiv;
pub mod gutenberg;
pub mod mangadex;
pub mod opds;
pub mod openlibrary;
pub mod reader;

use fl_core::{
    BookContent, CatalogItem, Chapter, ChapterPages, MediaKind, OpdsFeed, SearchBatchEvent,
    SearchQuery, SearchResult, SourceId, deduplicate_and_rank,
};
use reqwest::Client;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;
use tokio::task::JoinSet;

const USER_AGENT: &str = concat!(
    "Folio/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/tonio-sleep/folio)"
);
const CACHE_TTL: Duration = Duration::from_secs(300);

#[derive(Clone)]
struct CachedValue<T> {
    inserted_at: Instant,
    value: T,
}

#[derive(Clone)]
pub struct SourceClient {
    http: Client,
    search_cache: Arc<RwLock<HashMap<String, CachedValue<SearchResult>>>>,
    chapter_cache: Arc<RwLock<HashMap<String, CachedValue<Vec<Chapter>>>>>,
}

impl Default for SourceClient {
    fn default() -> Self {
        Self::new()
    }
}

impl SourceClient {
    pub fn new() -> Self {
        let http = Client::builder()
            .user_agent(USER_AGENT)
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(12))
            .pool_max_idle_per_host(12)
            .build()
            .expect("failed to build HTTP client");
        Self {
            http,
            search_cache: Arc::new(RwLock::new(HashMap::new())),
            chapter_cache: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    fn search_cache_key(query: &SearchQuery, opds_feeds: &[OpdsFeed]) -> String {
        let feed_sig: Vec<&str> = opds_feeds
            .iter()
            .filter(|f| f.enabled)
            .map(|f| f.url.as_str())
            .collect();
        format!(
            "{}|{:?}|{:?}|{:?}|{}|{}|{}|{}",
            query.q.trim().to_lowercase(),
            query.kind,
            query.sources,
            query.sort,
            query.page,
            query.limit,
            query.content_ratings.join(","),
            feed_sig.join(",")
        )
    }

    /// Concurrently queries every enabled source matching the query and merges results.
    pub async fn search(&self, query: &SearchQuery, opds_feeds: &[OpdsFeed]) -> SearchResult {
        self.search_streaming("", query, opds_feeds, |_| {}).await
    }

    /// Streaming federated search: invokes `on_batch` the instant EACH individual source
    /// responds (so fast sources render in <400ms without waiting on slower archives).
    pub async fn search_streaming<F>(
        &self,
        request_id: &str,
        query: &SearchQuery,
        opds_feeds: &[OpdsFeed],
        mut on_batch: F,
    ) -> SearchResult
    where
        F: FnMut(SearchBatchEvent),
    {
        let cache_key = Self::search_cache_key(query, opds_feeds);
        if let Some(cached) = self.search_cache.read().await.get(&cache_key)
            && cached.inserted_at.elapsed() < CACHE_TTL
        {
            return cached.value.clone();
        }

        let active_sources: Vec<SourceId> = if query.sources.is_empty() {
            match query.kind {
                Some(MediaKind::Manga) => vec![SourceId::MangaDex],
                Some(MediaKind::Paper) => vec![SourceId::Arxiv],
                Some(MediaKind::Book) => vec![
                    SourceId::Gutenberg,
                    SourceId::OpenLibrary,
                    SourceId::InternetArchive,
                    SourceId::StandardEbooks,
                ],
                None => vec![
                    SourceId::Gutenberg,
                    SourceId::MangaDex,
                    SourceId::OpenLibrary,
                    SourceId::Arxiv,
                ],
            }
        } else {
            query.sources.clone()
        };

        let mut join_set: JoinSet<(SourceId, String, Result<Vec<CatalogItem>, String>)> =
            JoinSet::new();

        for source in active_sources {
            let client = self.http.clone();
            let q = query.clone();
            join_set.spawn(async move {
                let res = match source {
                    SourceId::Gutenberg => gutenberg::search(&client, &q).await,
                    SourceId::OpenLibrary => openlibrary::search(&client, &q).await,
                    SourceId::InternetArchive => archive::search(&client, &q).await,
                    SourceId::StandardEbooks => opds::search_standard_ebooks(&client, &q).await,
                    SourceId::Arxiv => arxiv::search(&client, &q).await,
                    SourceId::MangaDex => mangadex::search(&client, &q).await,
                    SourceId::Opds => Ok(Vec::new()),
                };
                (source, source.display_name().to_string(), res)
            });
        }

        let include_opds = query.sources.is_empty() || query.sources.contains(&SourceId::Opds);
        if include_opds && !matches!(query.kind, Some(MediaKind::Manga | MediaKind::Paper)) {
            for feed in opds_feeds.iter().filter(|f| f.enabled) {
                let client = self.http.clone();
                let feed_url = feed.url.clone();
                let feed_name = feed.name.clone();
                let q_text = query.q.clone();
                let limit = query.limit as usize;
                join_set.spawn(async move {
                    let res =
                        opds::fetch_opds_feed(&client, &feed_url, SourceId::Opds, &q_text, limit)
                            .await;
                    (SourceId::Opds, feed_name, res)
                });
            }
        }

        let total_sources = join_set.len();
        let mut done_count = 0usize;
        let mut items: Vec<CatalogItem> = Vec::new();
        let mut warnings = Vec::new();

        while let Some(outcome) = join_set.join_next().await {
            done_count += 1;
            match outcome {
                Ok((source, name, Ok(mut found))) => {
                    if let Some(kind) = query.kind {
                        found.retain(|i| i.kind == kind);
                    }
                    on_batch(SearchBatchEvent {
                        request_id: request_id.to_string(),
                        source,
                        source_name: name,
                        items: found.clone(),
                        done_count,
                        total_sources,
                        warning: None,
                    });
                    items.append(&mut found);
                }
                Ok((source, name, Err(err))) => {
                    let msg = format!("{name}: {err}");
                    warnings.push(msg.clone());
                    on_batch(SearchBatchEvent {
                        request_id: request_id.to_string(),
                        source,
                        source_name: name,
                        items: Vec::new(),
                        done_count,
                        total_sources,
                        warning: Some(msg),
                    });
                }
                Err(join_err) => {
                    warnings.push(format!("Task error: {join_err}"));
                }
            }
        }

        let sorted = deduplicate_and_rank(items, query.sort, &query.q);
        let total = sorted.len();

        let result = SearchResult {
            items: sorted,
            total,
            page: query.page.max(1),
            has_more: total >= query.limit.max(1) as usize,
            warnings,
        };

        if !result.items.is_empty() {
            let mut guard = self.search_cache.write().await;
            if guard.len() > 64 {
                guard.clear();
            }
            guard.insert(
                cache_key,
                CachedValue {
                    inserted_at: Instant::now(),
                    value: result.clone(),
                },
            );
        }

        result
    }

    pub async fn get_manga_chapters(
        &self,
        manga_id: &str,
        language: Option<&str>,
        max_entries: u32,
        deduplicate: bool,
        content_ratings: &[String],
    ) -> Result<Vec<Chapter>, String> {
        let key = format!(
            "{}:{}:{}:{}:{}",
            manga_id,
            language.unwrap_or("all"),
            max_entries,
            deduplicate,
            content_ratings.join(",")
        );
        if let Some(cached) = self.chapter_cache.read().await.get(&key)
            && cached.inserted_at.elapsed() < CACHE_TTL
        {
            return Ok(cached.value.clone());
        }

        let chapters = mangadex::get_chapters(
            &self.http,
            manga_id,
            language,
            max_entries,
            deduplicate,
            content_ratings,
        )
        .await?;
        let mut guard = self.chapter_cache.write().await;
        if guard.len() > 64 {
            guard.clear();
        }
        guard.insert(
            key,
            CachedValue {
                inserted_at: Instant::now(),
                value: chapters.clone(),
            },
        );
        Ok(chapters)
    }

    pub async fn get_chapter_pages(&self, chapter_id: &str) -> Result<ChapterPages, String> {
        mangadex::get_chapter_pages(&self.http, chapter_id).await
    }

    pub async fn load_book_content(
        &self,
        item: &CatalogItem,
        local_path: Option<&str>,
    ) -> Result<BookContent, String> {
        reader::load_book_content(&self.http, item, local_path).await
    }

    /// Fetches plain text or HTML book content for simple preview callers.
    pub async fn fetch_text_preview(&self, url: &str) -> Result<String, String> {
        let resp = self
            .http
            .get(url)
            .send()
            .await
            .map_err(|e| format!("Failed to fetch book text: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Text fetch returned HTTP {}", resp.status()));
        }
        resp.text()
            .await
            .map_err(|e| format!("Failed to decode book text: {e}"))
    }
}
