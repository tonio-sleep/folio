//! Unified async catalog client fanning out searches across open book, paper,
//! manga (MangaDex), and custom OPDS providers.

pub mod archive;
pub mod arxiv;
pub mod gutenberg;
pub mod mangadex;
pub mod opds;
pub mod openlibrary;

use fl_core::{
    CatalogItem, Chapter, ChapterPages, MediaKind, OpdsFeed, SearchQuery, SearchResult, SourceId,
    deduplicate_and_sort,
};
use futures_util::future::join_all;
use reqwest::Client;
use std::time::Duration;

const USER_AGENT: &str = concat!("Folio/", env!("CARGO_PKG_VERSION"), " (+https://github.com/tonio-sleep/folio)");

#[derive(Clone)]
pub struct SourceClient {
    http: Client,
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
            .timeout(Duration::from_secs(18))
            .build()
            .expect("failed to build HTTP client");
        Self { http }
    }

    pub fn http(&self) -> &Client {
        &self.http
    }

    /// Concurrently queries every enabled source matching the query and merges results.
    pub async fn search(&self, query: &SearchQuery, opds_feeds: &[OpdsFeed]) -> SearchResult {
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
                    SourceId::OpenLibrary,
                    SourceId::MangaDex,
                    SourceId::Arxiv,
                ],
            }
        } else {
            query.sources.clone()
        };

        let mut tasks = Vec::new();
        for source in active_sources {
            let client = self.http.clone();
            let q = query.clone();
            tasks.push(tokio::spawn(async move {
                let res = match source {
                    SourceId::Gutenberg => gutenberg::search(&client, &q).await,
                    SourceId::OpenLibrary => openlibrary::search(&client, &q).await,
                    SourceId::InternetArchive => archive::search(&client, &q).await,
                    SourceId::StandardEbooks => opds::search_standard_ebooks(&client, &q).await,
                    SourceId::Arxiv => arxiv::search(&client, &q).await,
                    SourceId::MangaDex => mangadex::search(&client, &q).await,
                    SourceId::Opds => Ok(Vec::new()),
                };
                (source.display_name().to_string(), res)
            }));
        }

        // Also query any user-enabled custom OPDS catalogs when searching books or all.
        let include_opds = query.sources.is_empty() || query.sources.contains(&SourceId::Opds);
        if include_opds && !matches!(query.kind, Some(MediaKind::Manga | MediaKind::Paper)) {
            for feed in opds_feeds.iter().filter(|f| f.enabled) {
                let client = self.http.clone();
                let feed_url = feed.url.clone();
                let feed_name = feed.name.clone();
                let q_text = query.q.clone();
                let limit = query.limit as usize;
                tasks.push(tokio::spawn(async move {
                    let res =
                        opds::fetch_opds_feed(&client, &feed_url, SourceId::Opds, &q_text, limit)
                            .await;
                    (feed_name, res)
                }));
            }
        }

        let joined = join_all(tasks).await;
        let mut items: Vec<CatalogItem> = Vec::new();
        let mut warnings = Vec::new();

        for outcome in joined {
            match outcome {
                Ok((_name, Ok(mut found))) => items.append(&mut found),
                Ok((name, Err(err))) => warnings.push(format!("{name}: {err}")),
                Err(join_err) => warnings.push(format!("Task error: {join_err}")),
            }
        }

        if let Some(kind) = query.kind {
            items.retain(|i| i.kind == kind);
        }

        let sorted = deduplicate_and_sort(items, query.sort);
        let total = sorted.len();

        SearchResult {
            items: sorted,
            total,
            page: query.page.max(1),
            has_more: total >= query.limit.max(1) as usize,
            warnings,
        }
    }

    pub async fn get_manga_chapters(
        &self,
        manga_id: &str,
        language: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Chapter>, String> {
        mangadex::get_chapters(&self.http, manga_id, language, limit).await
    }

    pub async fn get_chapter_pages(&self, chapter_id: &str) -> Result<ChapterPages, String> {
        mangadex::get_chapter_pages(&self.http, chapter_id).await
    }

    /// Fetches plain text or HTML book content for the built-in reader.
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
