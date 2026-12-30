//! MangaDex official public v5 REST API provider.

use fl_core::{
    BookFormat, CatalogItem, Chapter, ChapterPages, FormatLink, MediaKind, SearchQuery, SortOrder,
    SourceId,
};
use reqwest::Client;
use serde::Deserialize;
use std::collections::HashMap;

const API_BASE: &str = "https://api.mangadex.org";

#[derive(Debug, Deserialize)]
struct MangaListResponse {
    #[serde(default)]
    data: Vec<MangaData>,
}

#[derive(Debug, Deserialize)]
struct MangaData {
    id: String,
    attributes: MangaAttributes,
    #[serde(default)]
    relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
struct MangaAttributes {
    title: HashMap<String, String>,
    #[serde(default)]
    description: HashMap<String, String>,
    year: Option<i32>,
    status: Option<String>,
    #[serde(rename = "originalLanguage")]
    original_language: Option<String>,
    #[serde(default)]
    tags: Vec<MangaTag>,
}

#[derive(Debug, Deserialize)]
struct MangaTag {
    attributes: TagAttributes,
}

#[derive(Debug, Deserialize)]
struct TagAttributes {
    name: HashMap<String, String>,
}

#[derive(Debug, Deserialize)]
struct Relationship {
    #[serde(rename = "type")]
    rel_type: String,
    attributes: Option<serde_json::Value>,
}

#[derive(Debug, Deserialize)]
struct FeedResponse {
    #[serde(default)]
    data: Vec<ChapterData>,
}

#[derive(Debug, Deserialize)]
struct ChapterData {
    id: String,
    attributes: ChapterAttributes,
    #[serde(default)]
    relationships: Vec<Relationship>,
}

#[derive(Debug, Deserialize)]
struct ChapterAttributes {
    volume: Option<String>,
    chapter: Option<String>,
    title: Option<String>,
    #[serde(rename = "translatedLanguage")]
    translated_language: Option<String>,
    pages: Option<u32>,
    #[serde(rename = "publishAt")]
    publish_at: Option<String>,
    #[serde(rename = "externalUrl")]
    external_url: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AtHomeResponse {
    #[serde(rename = "baseUrl")]
    base_url: String,
    chapter: AtHomeChapter,
}

#[derive(Debug, Deserialize)]
struct AtHomeChapter {
    hash: String,
    #[serde(default)]
    data: Vec<String>,
    #[serde(default, rename = "dataSaver")]
    data_saver: Vec<String>,
}

pub async fn search(client: &Client, query: &SearchQuery) -> Result<Vec<CatalogItem>, String> {
    let limit = query.limit.clamp(1, 32);
    let offset = query.page.saturating_sub(1) * limit;
    let order = match query.sort {
        SortOrder::Recent => "order[latestUploadedChapter]=desc",
        SortOrder::TitleAsc => "order[title]=asc",
        SortOrder::YearDesc => "order[year]=desc",
        SortOrder::Popular | SortOrder::Relevance => "order[followedCount]=desc",
    };

    let mut url = format!(
        "{API_BASE}/manga?limit={limit}&offset={offset}&includes[]=cover_art&includes[]=author&includes[]=artist&contentRating[]=safe&contentRating[]=suggestive&{order}"
    );
    if !query.q.trim().is_empty() {
        url.push_str("&title=");
        url.push_str(&urlencoding::encode(query.q.trim()));
    }

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("MangaDex request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("MangaDex returned HTTP {}", resp.status()));
    }

    let payload: MangaListResponse = resp
        .json()
        .await
        .map_err(|e| format!("MangaDex decode failed: {e}"))?;

    Ok(parse_manga_list(payload.data))
}

pub fn parse_manga_json(raw: &str) -> Result<Vec<CatalogItem>, String> {
    let payload: MangaListResponse =
        serde_json::from_str(raw).map_err(|e| format!("MangaDex decode failed: {e}"))?;
    Ok(parse_manga_list(payload.data))
}

fn parse_manga_list(list: Vec<MangaData>) -> Vec<CatalogItem> {
    list.into_iter()
        .map(|m| {
            let title = pick_localized(&m.attributes.title).unwrap_or_else(|| "Untitled Manga".into());
            let description = pick_localized(&m.attributes.description);

            let mut authors = Vec::new();
            let mut cover_file: Option<String> = None;

            for rel in &m.relationships {
                if (rel.rel_type == "author" || rel.rel_type == "artist")
                    && let Some(name) = rel
                        .attributes
                        .as_ref()
                        .and_then(|a| a.get("name"))
                        .and_then(|n| n.as_str())
                {
                    let name_s = name.to_string();
                    if !authors.contains(&name_s) {
                        authors.push(name_s);
                    }
                } else if rel.rel_type == "cover_art"
                    && let Some(file) = rel
                        .attributes
                        .as_ref()
                        .and_then(|a| a.get("fileName"))
                        .and_then(|n| n.as_str())
                {
                    cover_file = Some(file.to_string());
                }
            }

            let cover_url = cover_file
                .map(|file| format!("https://uploads.mangadex.org/covers/{}/{file}.512.jpg", m.id));

            let tags: Vec<String> = m
                .attributes
                .tags
                .into_iter()
                .filter_map(|t| pick_localized(&t.attributes.name))
                .take(6)
                .collect();

            let source_url = format!("https://mangadex.org/title/{}", m.id);

            CatalogItem {
                id: format!("mangadex:{}", m.id),
                source: SourceId::MangaDex,
                kind: MediaKind::Manga,
                title,
                subtitle: None,
                authors,
                year: m.attributes.year,
                language: m.attributes.original_language,
                description,
                cover_url,
                source_url: Some(source_url.clone()),
                tags,
                rating: None,
                downloads: None,
                status: m.attributes.status.map(|s| capitalize(&s)),
                isbn: None,
                formats: vec![
                    FormatLink {
                        format: BookFormat::Cbz,
                        label: "Save Chapter CBZ".into(),
                        url: source_url.clone(),
                        mime_type: Some("application/vnd.comicbook+zip".into()),
                        size_bytes: None,
                    },
                    FormatLink {
                        format: BookFormat::Web,
                        label: "MangaDex".into(),
                        url: source_url,
                        mime_type: Some("text/html".into()),
                        size_bytes: None,
                    },
                ],
                chapter_count: None,
            }
        })
        .collect()
}

pub async fn get_chapters(
    client: &Client,
    manga_id: &str,
    language: Option<&str>,
    limit: u32,
) -> Result<Vec<Chapter>, String> {
    let raw_id = manga_id.trim_start_matches("mangadex:");
    let mut url = format!(
        "{API_BASE}/manga/{raw_id}/feed?limit={}&includes[]=scanlation_group&order[volume]=desc&order[chapter]=desc&contentRating[]=safe&contentRating[]=suggestive",
        limit.clamp(1, 100)
    );
    if let Some(lang) = language
        && !lang.is_empty()
        && lang != "all"
    {
        url.push_str("&translatedLanguage[]=");
        url.push_str(&urlencoding::encode(lang));
    }

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("MangaDex chapter feed failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("MangaDex feed returned HTTP {}", resp.status()));
    }

    let payload: FeedResponse = resp
        .json()
        .await
        .map_err(|e| format!("MangaDex feed decode failed: {e}"))?;

    Ok(payload
        .data
        .into_iter()
        .map(|ch| {
            let group = ch
                .relationships
                .iter()
                .find(|r| r.rel_type == "scanlation_group")
                .and_then(|r| r.attributes.as_ref())
                .and_then(|a| a.get("name"))
                .and_then(|n| n.as_str())
                .map(str::to_string);

            Chapter {
                id: ch.id,
                manga_id: format!("mangadex:{raw_id}"),
                source: SourceId::MangaDex,
                volume: ch.attributes.volume,
                chapter: ch.attributes.chapter,
                title: ch.attributes.title.filter(|t| !t.trim().is_empty()),
                language: ch
                    .attributes
                    .translated_language
                    .unwrap_or_else(|| "en".into()),
                scanlation_group: group,
                pages: ch.attributes.pages.unwrap_or(0),
                published_at: ch.attributes.publish_at,
                external_url: ch.attributes.external_url,
            }
        })
        .collect())
}

pub async fn get_chapter_pages(client: &Client, chapter_id: &str) -> Result<ChapterPages, String> {
    let url = format!("{API_BASE}/at-home/server/{chapter_id}");
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("MangaDex At-Home request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("MangaDex At-Home returned HTTP {}", resp.status()));
    }

    let payload: AtHomeResponse = resp
        .json()
        .await
        .map_err(|e| format!("MangaDex At-Home decode failed: {e}"))?;

    let pages = payload
        .chapter
        .data
        .into_iter()
        .map(|file| format!("{}/data/{}/{file}", payload.base_url, payload.chapter.hash))
        .collect();

    let data_saver_pages = payload
        .chapter
        .data_saver
        .into_iter()
        .map(|file| {
            format!(
                "{}/data-saver/{}/{file}",
                payload.base_url, payload.chapter.hash
            )
        })
        .collect();

    Ok(ChapterPages {
        chapter_id: chapter_id.to_string(),
        base_url: payload.base_url,
        hash: payload.chapter.hash,
        pages,
        data_saver_pages,
    })
}

fn pick_localized(map: &HashMap<String, String>) -> Option<String> {
    map.get("en")
        .or_else(|| map.get("ja-ro"))
        .or_else(|| map.values().next())
        .cloned()
}

fn capitalize(input: &str) -> String {
    let mut chars = input.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mangadex_search_response() {
        let json = r#"{
            "data": [
                {
                    "id": "a1c7c817-4e59-43b7-9365-09675a149a6f",
                    "attributes": {
                        "title": {"en": "Frieren: Beyond Journey's End"},
                        "description": {"en": "An elf mage reflects on mortality."},
                        "year": 2020,
                        "status": "ongoing",
                        "originalLanguage": "ja",
                        "tags": [{"attributes": {"name": {"en": "Fantasy"}}}]
                    },
                    "relationships": [
                        {"type": "author", "attributes": {"name": "Kanehito Yamada"}},
                        {"type": "cover_art", "attributes": {"fileName": "cover.jpg"}}
                    ]
                }
            ]
        }"#;

        let items = parse_manga_json(json).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, MediaKind::Manga);
        assert_eq!(items[0].authors, vec!["Kanehito Yamada"]);
        assert!(
            items[0]
                .cover_url
                .as_deref()
                .unwrap()
                .contains("uploads.mangadex.org/covers/a1c7c817-4e59-43b7-9365-09675a149a6f/cover.jpg.512.jpg")
        );
    }
}
