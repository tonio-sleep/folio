//! Project Gutenberg provider via the public Gutendex JSON API.

use fl_core::{BookFormat, CatalogItem, FormatLink, MediaKind, SearchQuery, SourceId};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;

const BASE_URL: &str = "https://gutendex.com/books/";

#[derive(Debug, Deserialize)]
struct GutendexResponse {
    results: Vec<GutendexBook>,
}

#[derive(Debug, Deserialize)]
struct GutendexBook {
    id: u64,
    title: String,
    #[serde(default)]
    authors: Vec<GutendexPerson>,
    #[serde(default)]
    subjects: Vec<String>,
    #[serde(default)]
    bookshelves: Vec<String>,
    #[serde(default)]
    languages: Vec<String>,
    #[serde(default)]
    formats: HashMap<String, String>,
    #[serde(default)]
    download_count: u64,
    #[serde(default)]
    summaries: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct GutendexPerson {
    name: String,
    birth_year: Option<i32>,
    death_year: Option<i32>,
}

pub async fn search(client: &Client, query: &SearchQuery) -> Result<Vec<CatalogItem>, String> {
    let mut url = format!("{BASE_URL}?page={}", query.page.max(1));
    if !query.q.trim().is_empty() {
        url.push_str("&search=");
        url.push_str(&urlencoding::encode(query.q.trim()));
    }
    if let Some(lang) = &query.language
        && !lang.trim().is_empty()
    {
        url.push_str("&languages=");
        url.push_str(&urlencoding::encode(lang.trim()));
    }

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Gutendex request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Gutendex returned HTTP {}", resp.status()));
    }

    let payload: GutendexResponse = resp
        .json()
        .await
        .map_err(|e| format!("Gutendex JSON decode failed: {e}"))?;

    Ok(parse_books(payload.results, query.limit as usize))
}

pub fn parse_response_json(raw: &str, limit: usize) -> Result<Vec<CatalogItem>, String> {
    let payload: GutendexResponse =
        serde_json::from_str(raw).map_err(|e| format!("Gutendex JSON decode failed: {e}"))?;
    Ok(parse_books(payload.results, limit))
}

fn parse_books(books: Vec<GutendexBook>, limit: usize) -> Vec<CatalogItem> {
    books
        .into_iter()
        .take(limit.max(1))
        .map(|book| {
            let authors: Vec<String> = book
                .authors
                .iter()
                .map(|a| format_author_name(&a.name))
                .collect();

            let year = book
                .authors
                .first()
                .and_then(|a| a.death_year.or(a.birth_year));

            let cover_url = book
                .formats
                .get("image/jpeg")
                .cloned()
                .or_else(|| {
                    Some(format!(
                        "https://www.gutenberg.org/cache/epub/{}/pg{}.cover.medium.jpg",
                        book.id, book.id
                    ))
                });

            let mut formats = Vec::new();
            for (mime, link) in &book.formats {
                let lowered = mime.to_lowercase();
                if lowered.contains("epub+zip") {
                    formats.push(FormatLink {
                        format: BookFormat::Epub,
                        label: "EPUB".into(),
                        url: link.clone(),
                        mime_type: Some(mime.clone()),
                        size_bytes: None,
                    });
                } else if lowered.contains("application/pdf") {
                    formats.push(FormatLink {
                        format: BookFormat::Pdf,
                        label: "PDF".into(),
                        url: link.clone(),
                        mime_type: Some(mime.clone()),
                        size_bytes: None,
                    });
                } else if lowered.contains("x-mobipocket") {
                    formats.push(FormatLink {
                        format: BookFormat::Mobi,
                        label: "Kindle".into(),
                        url: link.clone(),
                        mime_type: Some(mime.clone()),
                        size_bytes: None,
                    });
                } else if lowered.starts_with("text/html") && !link.ends_with(".zip") {
                    formats.push(FormatLink {
                        format: BookFormat::Html,
                        label: "Read HTML".into(),
                        url: link.clone(),
                        mime_type: Some(mime.clone()),
                        size_bytes: None,
                    });
                } else if lowered.starts_with("text/plain") && !link.ends_with(".zip") {
                    formats.push(FormatLink {
                        format: BookFormat::Txt,
                        label: "Plain Text".into(),
                        url: link.clone(),
                        mime_type: Some(mime.clone()),
                        size_bytes: None,
                    });
                }
            }
            formats.sort_by_key(|f| f.format.priority());
            formats.dedup_by_key(|f| f.format);

            let mut tags = Vec::new();
            for s in book.bookshelves.into_iter().chain(book.subjects.into_iter()) {
                let cleaned = s.trim_start_matches("Browsing: ").trim().to_string();
                if !cleaned.is_empty() && !tags.contains(&cleaned) {
                    tags.push(cleaned);
                }
                if tags.len() >= 6 {
                    break;
                }
            }

            let description = book.summaries.into_iter().next().or_else(|| {
                if tags.is_empty() {
                    None
                } else {
                    Some(format!("Public-domain edition from Project Gutenberg. Topics: {}.", tags.join(", ")))
                }
            });

            CatalogItem {
                id: format!("gutenberg:{}", book.id),
                source: SourceId::Gutenberg,
                kind: MediaKind::Book,
                title: book.title,
                subtitle: None,
                authors,
                year,
                language: book.languages.into_iter().next(),
                description,
                cover_url,
                source_url: Some(format!("https://www.gutenberg.org/ebooks/{}", book.id)),
                tags,
                rating: None,
                downloads: Some(book.download_count),
                status: Some("Public Domain".into()),
                isbn: None,
                formats,
                chapter_count: None,
            }
        })
        .collect()
}

fn format_author_name(name: &str) -> String {
    let parts: Vec<&str> = name.split(',').map(str::trim).collect();
    if parts.len() == 2 && !parts[0].is_empty() && !parts[1].is_empty() {
        format!("{} {}", parts[1], parts[0])
    } else {
        name.trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_gutendex_payload() {
        let json = r#"{
            "results": [
                {
                    "id": 84,
                    "title": "Frankenstein; Or, The Modern Prometheus",
                    "authors": [{"name": "Shelley, Mary Wollstonecraft", "birth_year": 1797, "death_year": 1851}],
                    "subjects": ["Science fiction", "Gothic fiction"],
                    "bookshelves": ["Browsing: Literature"],
                    "languages": ["en"],
                    "formats": {
                        "application/epub+zip": "https://www.gutenberg.org/ebooks/84.epub3.images",
                        "text/plain; charset=us-ascii": "https://www.gutenberg.org/files/84/84-0.txt",
                        "image/jpeg": "https://www.gutenberg.org/cache/epub/84/pg84.cover.medium.jpg"
                    },
                    "download_count": 145000
                }
            ]
        }"#;

        let items = parse_response_json(json, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "gutenberg:84");
        assert_eq!(items[0].authors, vec!["Mary Wollstonecraft Shelley"]);
        assert_eq!(items[0].formats[0].format, BookFormat::Epub);
        assert_eq!(items[0].downloads, Some(145000));
    }
}
