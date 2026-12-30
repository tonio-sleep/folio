//! Internet Archive open public-domain texts provider.

use fl_core::{BookFormat, CatalogItem, FormatLink, MediaKind, SearchQuery, SourceId};
use reqwest::Client;
use serde::Deserialize;

const SEARCH_URL: &str = "https://archive.org/advancedsearch.php";

#[derive(Debug, Deserialize)]
struct ArchiveResponse {
    response: ArchiveBody,
}

#[derive(Debug, Deserialize)]
struct ArchiveBody {
    #[serde(default)]
    docs: Vec<ArchiveDoc>,
}

#[derive(Debug, Deserialize)]
struct ArchiveDoc {
    identifier: String,
    title: Option<String>,
    #[serde(default)]
    creator: Option<serde_json::Value>,
    year: Option<serde_json::Value>,
    description: Option<serde_json::Value>,
    downloads: Option<u64>,
    #[serde(default)]
    subject: Option<serde_json::Value>,
}

pub async fn search(client: &Client, query: &SearchQuery) -> Result<Vec<CatalogItem>, String> {
    let user_q = if query.q.trim().is_empty() {
        "public domain classic"
    } else {
        query.q.trim()
    };

    // Restrict strictly to open, non-restricted text collections on Internet Archive.
    let lucene_query = format!(
        "({}) AND mediatype:texts AND -collection:inlibrary",
        user_q.replace('"', "")
    );

    let url = format!(
        "{SEARCH_URL}?q={}&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=year&fl[]=description&fl[]=downloads&fl[]=subject&sort[]=downloads+desc&rows={}&page={}&output=json",
        urlencoding::encode(&lucene_query),
        query.limit.clamp(1, 30),
        query.page.max(1)
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("Internet Archive request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("Internet Archive returned HTTP {}", resp.status()));
    }

    let payload: ArchiveResponse = resp
        .json()
        .await
        .map_err(|e| format!("Internet Archive decode failed: {e}"))?;

    Ok(payload
        .response
        .docs
        .into_iter()
        .filter_map(convert_doc)
        .collect())
}

fn convert_doc(doc: ArchiveDoc) -> Option<CatalogItem> {
    let title = doc.title?;
    let id = doc.identifier;
    let authors = value_to_strings(doc.creator);
    let tags: Vec<String> = value_to_strings(doc.subject).into_iter().take(6).collect();
    let description = value_to_strings(doc.description).into_iter().next();
    let year = doc.year.and_then(|v| match v {
        serde_json::Value::Number(n) => n.as_i64().map(|x| x as i32),
        serde_json::Value::String(s) => s.chars().take(4).collect::<String>().parse::<i32>().ok(),
        _ => None,
    });

    let formats = vec![
        FormatLink {
            format: BookFormat::Epub,
            label: "EPUB".into(),
            url: format!("https://archive.org/download/{id}/{id}.epub"),
            mime_type: Some("application/epub+zip".into()),
            size_bytes: None,
        },
        FormatLink {
            format: BookFormat::Pdf,
            label: "PDF".into(),
            url: format!("https://archive.org/download/{id}/{id}.pdf"),
            mime_type: Some("application/pdf".into()),
            size_bytes: None,
        },
        FormatLink {
            format: BookFormat::Txt,
            label: "Plain Text".into(),
            url: format!("https://archive.org/download/{id}/{id}_djvu.txt"),
            mime_type: Some("text/plain".into()),
            size_bytes: None,
        },
    ];

    Some(CatalogItem {
        id: format!("archive:{id}"),
        source: SourceId::InternetArchive,
        kind: MediaKind::Book,
        title,
        subtitle: None,
        authors,
        year,
        language: None,
        description,
        cover_url: Some(format!("https://archive.org/services/img/{id}")),
        source_url: Some(format!("https://archive.org/details/{id}")),
        tags,
        rating: None,
        downloads: doc.downloads,
        status: Some("Internet Archive".into()),
        isbn: None,
        formats,
        chapter_count: None,
    })
}

fn value_to_strings(val: Option<serde_json::Value>) -> Vec<String> {
    match val {
        Some(serde_json::Value::String(s)) => vec![s],
        Some(serde_json::Value::Array(arr)) => arr
            .into_iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        _ => vec![],
    }
}
