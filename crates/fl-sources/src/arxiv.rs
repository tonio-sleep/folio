//! arXiv open-access research papers & monographs provider (Atom API).

use fl_core::{BookFormat, CatalogItem, FormatLink, MediaKind, SearchQuery, SourceId};
use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::Client;

const API_URL: &str = "https://export.arxiv.org/api/query";

pub async fn search(client: &Client, query: &SearchQuery) -> Result<Vec<CatalogItem>, String> {
    let q = if query.q.trim().is_empty() {
        "cat:cs.AI OR cat:physics.pop-ph"
    } else {
        query.q.trim()
    };

    let start = query.page.saturating_sub(1) * query.limit.clamp(1, 20);
    let url = format!(
        "{API_URL}?search_query=all:{}&start={start}&max_results={}",
        urlencoding::encode(q),
        query.limit.clamp(1, 20)
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("arXiv request failed: {e}"))?;

    if !resp.status().is_success() {
        return Err(format!("arXiv returned HTTP {}", resp.status()));
    }

    let xml = resp
        .text()
        .await
        .map_err(|e| format!("arXiv body read failed: {e}"))?;

    parse_arxiv_atom(&xml)
}

pub fn parse_arxiv_atom(xml: &str) -> Result<Vec<CatalogItem>, String> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut items = Vec::new();
    let mut in_entry = false;
    let mut current_tag = String::new();

    let mut id = String::new();
    let mut title = String::new();
    let mut summary = String::new();
    let mut published = String::new();
    let mut authors = Vec::new();
    let mut tags = Vec::new();
    let mut pdf_url: Option<String> = None;

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    in_entry = true;
                    id.clear();
                    title.clear();
                    summary.clear();
                    published.clear();
                    authors.clear();
                    tags.clear();
                    pdf_url = None;
                } else if in_entry {
                    if name == "link" {
                        let mut href = None;
                        let mut link_title = None;
                        for attr in e.attributes().flatten() {
                            let k = String::from_utf8_lossy(attr.key.as_ref());
                            let v = attr.unescape_value().unwrap_or_default().to_string();
                            if k == "href" {
                                href = Some(v);
                            } else if k == "title" {
                                link_title = Some(v);
                            }
                        }
                        if link_title.as_deref() == Some("pdf") {
                            pdf_url = href;
                        }
                    } else if name == "category" {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"term"
                                && let Ok(v) = attr.unescape_value()
                            {
                                tags.push(v.to_string());
                            }
                        }
                    }
                    current_tag = name;
                }
            }
            Ok(Event::Empty(e)) if in_entry => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "link" {
                    let mut href = None;
                    let mut link_title = None;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref());
                        let v = attr.unescape_value().unwrap_or_default().to_string();
                        if k == "href" {
                            href = Some(v);
                        } else if k == "title" {
                            link_title = Some(v);
                        }
                    }
                    if link_title.as_deref() == Some("pdf") {
                        pdf_url = href;
                    }
                } else if name == "category" {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"term"
                            && let Ok(v) = attr.unescape_value()
                        {
                            tags.push(v.to_string());
                        }
                    }
                }
            }
            Ok(Event::Text(e)) if in_entry => {
                let text = e.unescape().unwrap_or_default().replace('\n', " ");
                match current_tag.as_str() {
                    "id" => id.push_str(&text),
                    "title" => title.push_str(&text),
                    "summary" => summary.push_str(&text),
                    "published" => published.push_str(&text),
                    "name" => authors.push(text.trim().to_string()),
                    _ => {}
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" && in_entry {
                    in_entry = false;
                    let slug = id.rsplit('/').next().unwrap_or(&id).to_string();
                    let resolved_pdf = pdf_url
                        .clone()
                        .unwrap_or_else(|| format!("https://arxiv.org/pdf/{slug}.pdf"));
                    let year = published.get(0..4).and_then(|y| y.parse::<i32>().ok());

                    items.push(CatalogItem {
                        id: format!("arxiv:{slug}"),
                        source: SourceId::Arxiv,
                        kind: MediaKind::Paper,
                        title: collapse_ws(&title),
                        subtitle: None,
                        authors: authors.clone(),
                        year,
                        language: Some("en".into()),
                        description: Some(collapse_ws(&summary)),
                        cover_url: None,
                        source_url: Some(id.trim().to_string()),
                        tags: tags.iter().take(5).cloned().collect(),
                        rating: None,
                        downloads: None,
                        status: Some("Open Access".into()),
                        isbn: None,
                        formats: vec![
                            FormatLink {
                                format: BookFormat::Pdf,
                                label: "PDF".into(),
                                url: resolved_pdf,
                                mime_type: Some("application/pdf".into()),
                                size_bytes: None,
                            },
                            FormatLink {
                                format: BookFormat::Web,
                                label: "Abstract".into(),
                                url: id.trim().to_string(),
                                mime_type: Some("text/html".into()),
                                size_bytes: None,
                            },
                        ],
                        chapter_count: None,
                    });
                }
                current_tag.clear();
            }
            Ok(Event::Eof) => break,
            Err(err) => return Err(format!("arXiv XML parse error: {err}")),
            _ => {}
        }
    }

    Ok(items)
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_arxiv_atom_feed() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
        <feed xmlns="http://www.w3.org/2005/Atom">
          <entry>
            <id>http://arxiv.org/abs/1706.03762v7</id>
            <published>2017-06-12T17:57:34Z</published>
            <title>Attention Is All You Need</title>
            <summary>The dominant sequence transduction models...</summary>
            <author><name>Ashish Vaswani</name></author>
            <link title="pdf" href="https://arxiv.org/pdf/1706.03762v7" rel="related" type="application/pdf"/>
            <category term="cs.CL"/>
          </entry>
        </feed>"#;
        let items = parse_arxiv_atom(xml).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].title, "Attention Is All You Need");
        assert_eq!(items[0].year, Some(2017));
        assert_eq!(items[0].formats[0].format, BookFormat::Pdf);
    }
}
