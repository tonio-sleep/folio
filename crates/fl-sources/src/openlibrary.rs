//! Open Library search provider with multi-fallback high-res cover resolution
//! (`cover_i` -> `cover_edition_key` -> `isbn`) and Internet Archive open-access links.

use fl_core::{BookFormat, CatalogItem, FormatLink, MediaKind, SearchQuery, SourceId};
use reqwest::Client;
use serde::Deserialize;

const SEARCH_URL: &str = "https://openlibrary.org/search.json";

#[derive(Debug, Deserialize)]
struct OpenLibraryResponse {
    #[serde(default)]
    docs: Vec<OpenLibraryDoc>,
}

#[derive(Debug, Deserialize)]
struct OpenLibraryDoc {
    key: Option<String>,
    title: Option<String>,
    subtitle: Option<String>,
    #[serde(default)]
    author_name: Vec<String>,
    first_publish_year: Option<i32>,
    cover_i: Option<u64>,
    cover_edition_key: Option<String>,
    #[serde(default)]
    ia: Vec<String>,
    #[serde(default)]
    public_scan_b: bool,
    #[serde(default)]
    language: Vec<String>,
    #[serde(default)]
    subject: Vec<String>,
    #[serde(default)]
    isbn: Vec<String>,
    ratings_average: Option<f32>,
    edition_count: Option<u64>,
}

pub async fn search(client: &Client, query: &SearchQuery) -> Result<Vec<CatalogItem>, String> {
    let q = if query.q.trim().is_empty() {
        "classic literature"
    } else {
        query.q.trim()
    };

    let url = format!(
        "{SEARCH_URL}?q={}&page={}&limit={}&fields=key,title,subtitle,author_name,first_publish_year,cover_i,cover_edition_key,ia,public_scan_b,language,subject,isbn,ratings_average,edition_count",
        urlencoding::encode(q),
        query.page.max(1),
        query.limit.clamp(1, 40)
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Open Library request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Open Library returned HTTP {}", resp.status()));
    }

    let payload: OpenLibraryResponse = resp
        .json()
        .await
        .map_err(|e| format!("Open Library decode failed: {e}"))?;

    Ok(parse_docs(payload.docs))
}

pub fn parse_response_json(raw: &str) -> Result<Vec<CatalogItem>, String> {
    let payload: OpenLibraryResponse =
        serde_json::from_str(raw).map_err(|e| format!("Open Library decode failed: {e}"))?;
    Ok(parse_docs(payload.docs))
}

fn parse_docs(docs: Vec<OpenLibraryDoc>) -> Vec<CatalogItem> {
    docs.into_iter()
        .filter_map(|doc| {
            let key = doc.key?;
            let title = doc.title?;
            let work_id = key.trim_start_matches("/works/");
            let first_isbn = doc.isbn.first().cloned();

            // Multi-tier cover resolution with `?default=false` so missing covers cleanly 404
            // instead of returning a blank 1x1 pixel GIF.
            let cover_url = doc
                .cover_i
                .map(|id| format!("https://covers.openlibrary.org/b/id/{id}-L.jpg?default=false"))
                .or_else(|| {
                    doc.cover_edition_key.as_deref().map(|olid| {
                        format!("https://covers.openlibrary.org/b/olid/{olid}-L.jpg?default=false")
                    })
                })
                .or_else(|| {
                    first_isbn.as_deref().map(|isbn| {
                        format!("https://covers.openlibrary.org/b/isbn/{isbn}-L.jpg?default=false")
                    })
                })
                .or_else(|| {
                    doc.ia
                        .first()
                        .map(|ia| format!("https://archive.org/services/img/{ia}"))
                });

            let mut formats = Vec::new();
            if doc.public_scan_b
                && let Some(ia_id) = doc.ia.first()
            {
                formats.push(FormatLink {
                    format: BookFormat::Epub,
                    label: "EPUB (Archive)".into(),
                    url: format!("https://archive.org/download/{ia_id}/{ia_id}.epub"),
                    mime_type: Some("application/epub+zip".into()),
                    size_bytes: None,
                });
                formats.push(FormatLink {
                    format: BookFormat::Pdf,
                    label: "PDF (Archive)".into(),
                    url: format!("https://archive.org/download/{ia_id}/{ia_id}.pdf"),
                    mime_type: Some("application/pdf".into()),
                    size_bytes: None,
                });
                formats.push(FormatLink {
                    format: BookFormat::Txt,
                    label: "Plain Text".into(),
                    url: format!("https://archive.org/download/{ia_id}/{ia_id}_djvu.txt"),
                    mime_type: Some("text/plain".into()),
                    size_bytes: None,
                });
            }

            let source_url = format!("https://openlibrary.org{key}");
            formats.push(FormatLink {
                format: BookFormat::Web,
                label: "Open Library".into(),
                url: source_url.clone(),
                mime_type: Some("text/html".into()),
                size_bytes: None,
            });

            let status = if doc.public_scan_b && !doc.ia.is_empty() {
                "Open Access".to_string()
            } else {
                "Catalog Record".to_string()
            };

            Some(CatalogItem {
                id: format!("openlibrary:{work_id}"),
                source: SourceId::OpenLibrary,
                kind: MediaKind::Book,
                title,
                subtitle: doc.subtitle,
                authors: doc.author_name,
                year: doc.first_publish_year,
                language: doc.language.into_iter().next(),
                description: None,
                cover_url,
                source_url: Some(source_url),
                tags: doc.subject.into_iter().take(6).collect(),
                rating: doc.ratings_average.map(|r| (r * 10.0).round() / 10.0),
                downloads: doc.edition_count,
                status: Some(status),
                isbn: first_isbn,
                formats,
                chapter_count: None,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_open_library_public_scan_doc() {
        let json = r#"{
            "docs": [
                {
                    "key": "/works/OL45804W",
                    "title": "The Great Gatsby",
                    "author_name": ["F. Scott Fitzgerald"],
                    "first_publish_year": 1925,
                    "cover_i": 8432047,
                    "ia": ["greatgatsby00fitz"],
                    "public_scan_b": true,
                    "language": ["eng"],
                    "subject": ["Classic Literature", "Jazz Age"],
                    "isbn": ["9780743273565"],
                    "ratings_average": 4.28
                }
            ]
        }"#;
        let items = parse_response_json(json).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].id, "openlibrary:OL45804W");
        assert_eq!(items[0].preferred_format().unwrap().format, BookFormat::Epub);
        assert_eq!(items[0].rating, Some(4.3));
        assert!(items[0].cover_url.as_deref().unwrap().contains("default=false"));
    }
}
