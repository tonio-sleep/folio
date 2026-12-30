//! Standard Ebooks & Generic OPDS 1.2 Atom catalog provider.
//!
//! Allows Folio to browse Standard Ebooks as well as any user-configured
//! self-hosted or public OPDS catalog (Calibre, Kavita, Komga, Feedbooks, etc.).

use fl_core::{BookFormat, CatalogItem, FormatLink, MediaKind, SearchQuery, SourceId};
use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::Client;

const STANDARD_EBOOKS_OPDS: &str = "https://standardebooks.org/feeds/opds/all";

pub async fn search_standard_ebooks(
    client: &Client,
    query: &SearchQuery,
) -> Result<Vec<CatalogItem>, String> {
    let url = if query.q.trim().is_empty() {
        STANDARD_EBOOKS_OPDS.to_string()
    } else {
        format!(
            "https://standardebooks.org/ebooks?query={}",
            urlencoding::encode(query.q.trim())
        )
    };

    // Always query the clean OPDS Atom feed and filter locally if a search query is given.
    let _ = url;
    fetch_opds_feed(
        client,
        STANDARD_EBOOKS_OPDS,
        SourceId::StandardEbooks,
        &query.q,
        query.limit as usize,
    )
    .await
}

pub async fn fetch_opds_feed(
    client: &Client,
    feed_url: &str,
    source: SourceId,
    filter_query: &str,
    limit: usize,
) -> Result<Vec<CatalogItem>, String> {
    let resp = client
        .get(feed_url)
        .header("Accept", "application/atom+xml, application/xml, text/xml")
        .send()
        .await
        .map_err(|e| format!("OPDS feed request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("OPDS feed returned HTTP {}", resp.status()));
    }

    let xml = resp
        .text()
        .await
        .map_err(|e| format!("OPDS body read failed: {e}"))?;

    let mut items = parse_opds_atom(&xml, source)?;
    let needle = filter_query.trim().to_lowercase();
    if !needle.is_empty() {
        items.retain(|item| {
            item.title.to_lowercase().contains(&needle)
                || item
                    .authors
                    .iter()
                    .any(|a| a.to_lowercase().contains(&needle))
                || item.tags.iter().any(|t| t.to_lowercase().contains(&needle))
        });
    }

    items.truncate(limit.max(1));
    Ok(items)
}

pub fn parse_opds_atom(xml: &str, source: SourceId) -> Result<Vec<CatalogItem>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut items = Vec::new();
    let mut in_entry = false;
    let mut current_tag = String::new();

    let mut id = String::new();
    let mut title = String::new();
    let mut summary = String::new();
    let mut issued = String::new();
    let mut language = String::new();
    let mut authors = Vec::new();
    let mut tags = Vec::new();
    let mut cover_url: Option<String> = None;
    let mut source_url: Option<String> = None;
    let mut formats = Vec::new();

    fn parse_link(
        attrs: quick_xml::events::attributes::Attributes<'_>,
        cover_url: &mut Option<String>,
        source_url: &mut Option<String>,
        formats: &mut Vec<FormatLink>,
    ) {
        let mut rel = String::new();
        let mut href = String::new();
        let mut mime = String::new();
        for attr in attrs.flatten() {
            let key = String::from_utf8_lossy(attr.key.as_ref());
            let val = attr.unescape_value().unwrap_or_default().to_string();
            match key.as_ref() {
                "rel" => rel = val,
                "href" => href = val,
                "type" => mime = val,
                _ => {}
            }
        }
        if href.is_empty() {
            return;
        }
        if rel.contains("opds-spec.org/image") && !rel.contains("thumbnail") {
            *cover_url = Some(href.clone());
        } else if rel.contains("opds-spec.org/image/thumbnail") && cover_url.is_none() {
            *cover_url = Some(href.clone());
        } else if rel.contains("opds-spec.org/acquisition") {
            let lowered = mime.to_lowercase();
            let format = if lowered.contains("epub") {
                BookFormat::Epub
            } else if lowered.contains("pdf") {
                BookFormat::Pdf
            } else if lowered.contains("cbz") || lowered.contains("comicbook") {
                BookFormat::Cbz
            } else if lowered.contains("mobipocket") || lowered.contains("kindle") {
                BookFormat::Mobi
            } else {
                BookFormat::Web
            };
            formats.push(FormatLink {
                format,
                label: format.badge().to_string(),
                url: href,
                mime_type: if mime.is_empty() { None } else { Some(mime) },
                size_bytes: None,
            });
        } else if rel == "alternate" && source_url.is_none() {
            *source_url = Some(href);
        }
    }

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    in_entry = true;
                    id.clear();
                    title.clear();
                    summary.clear();
                    issued.clear();
                    language.clear();
                    authors.clear();
                    tags.clear();
                    cover_url = None;
                    source_url = None;
                    formats.clear();
                } else if in_entry {
                    if name == "link" {
                        parse_link(e.attributes(), &mut cover_url, &mut source_url, &mut formats);
                    } else if name == "category" {
                        for attr in e.attributes().flatten() {
                            if (attr.key.as_ref() == b"label" || attr.key.as_ref() == b"term")
                                && let Ok(v) = attr.unescape_value()
                            {
                                let s = v.trim().to_string();
                                if !s.is_empty() && !tags.contains(&s) {
                                    tags.push(s);
                                }
                            }
                        }
                    }
                    current_tag = name;
                }
            }
            Ok(Event::Empty(e)) if in_entry => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "link" {
                    parse_link(e.attributes(), &mut cover_url, &mut source_url, &mut formats);
                } else if name == "category" {
                    for attr in e.attributes().flatten() {
                        if (attr.key.as_ref() == b"label" || attr.key.as_ref() == b"term")
                            && let Ok(v) = attr.unescape_value()
                        {
                            let s = v.trim().to_string();
                            if !s.is_empty() && !tags.contains(&s) {
                                tags.push(s);
                            }
                        }
                    }
                }
            }
            Ok(Event::Text(e)) if in_entry => {
                let text = e.unescape().unwrap_or_default().to_string();
                match current_tag.as_str() {
                    "id" => id.push_str(&text),
                    "title" => title.push_str(&text),
                    "summary" => summary.push_str(&text),
                    "dcterms:issued" | "published" | "updated" => {
                        if issued.is_empty() {
                            issued.push_str(&text);
                        }
                    }
                    "dcterms:language" => language.push_str(&text),
                    "name" => authors.push(text.trim().to_string()),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" && in_entry {
                    in_entry = false;
                    let year = issued.get(0..4).and_then(|y| y.parse::<i32>().ok());
                    let prefix = match source {
                        SourceId::StandardEbooks => "standard-ebooks",
                        _ => "opds",
                    };
                    let mut entry_formats = formats.clone();
                    entry_formats.sort_by_key(|f| f.format.priority());
                    entry_formats.dedup_by_key(|f| f.format);

                    if !title.trim().is_empty() {
                        items.push(CatalogItem {
                            id: format!("{prefix}:{}", id.trim()),
                            source,
                            kind: MediaKind::Book,
                            title: title.trim().to_string(),
                            subtitle: None,
                            authors: authors.clone(),
                            year,
                            language: if language.trim().is_empty() {
                                Some("en".into())
                            } else {
                                Some(language.trim().to_string())
                            },
                            description: if summary.trim().is_empty() {
                                None
                            } else {
                                Some(summary.trim().to_string())
                            },
                            cover_url: cover_url.clone(),
                            source_url: source_url.clone(),
                            tags: tags.iter().take(6).cloned().collect(),
                            rating: None,
                            downloads: None,
                            status: Some(source.display_name().to_string()),
                            isbn: None,
                            formats: entry_formats,
                            chapter_count: None,
                        });
                    }
                }
                current_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("OPDS XML parse error: {err}")),
            _ => {}
        }
    }

    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_opds_atom_entries() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom" xmlns:dcterms="http://purl.org/dc/terms/">
          <entry>
            <id>https://standardebooks.org/ebooks/jane-austen/pride-and-prejudice</id>
            <title>Pride and Prejudice</title>
            <author><name>Jane Austen</name></author>
            <summary>A classic novel of manners.</summary>
            <dcterms:issued>1813</dcterms:issued>
            <link rel="http://opds-spec.org/image" href="https://standardebooks.org/cover.jpg" type="image/jpeg"/>
            <link rel="http://opds-spec.org/acquisition" href="https://standardebooks.org/book.epub" type="application/epub+zip"/>
            <category label="Romance"/>
          </entry>
        </feed>"#;

        let items = parse_opds_atom(xml, SourceId::StandardEbooks).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Pride and Prejudice");
        assert_eq!(items[0].authors, vec!["Jane Austen"]);
        assert_eq!(items[0].year, Some(1813));
        assert_eq!(items[0].formats[0].format, BookFormat::Epub);
    }
}
