//! Real EPUB, HTML, Plain Text, and PDF content loader for Folio's built-in reader.
//!
//! Reads directly from disk if the book is already downloaded locally, or streams
//! from the open-access edition URL and extracts structured chapters & paragraphs.

use fl_core::{BookChapter, BookContent, BookFormat, CatalogItem};
use quick_xml::Reader;
use quick_xml::events::Event;
use reqwest::Client;
use std::collections::HashMap;
use std::fs;
use std::io::{Cursor, Read};
use std::path::Path;

pub async fn load_book_content(
    client: &Client,
    item: &CatalogItem,
    local_path: Option<&str>,
) -> Result<BookContent, String> {
    // 1. Prefer local file on disk for instant zero-network reading
    if let Some(path_str) = local_path
        && Path::new(path_str).exists()
    {
        let ext = Path::new(path_str)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        if ext == "epub"
            && let Ok(bytes) = fs::read(path_str)
            && let Ok(chapters) = parse_epub_bytes(&bytes)
            && !chapters.is_empty()
        {
            return Ok(BookContent {
                title: item.title.clone(),
                authors: item.authors.clone(),
                format: BookFormat::Epub,
                chapters,
                pdf_url: None,
                source_note: format!("Loaded locally from {path_str}"),
            });
        } else if (ext == "txt" || ext == "html" || ext == "htm")
            && let Ok(raw) = fs::read_to_string(path_str)
        {
            let chapters = if ext == "txt" {
                split_plain_text_chapters(&raw)
            } else {
                split_html_chapters(&raw)
            };
            if !chapters.is_empty() {
                return Ok(BookContent {
                    title: item.title.clone(),
                    authors: item.authors.clone(),
                    format: if ext == "txt" {
                        BookFormat::Txt
                    } else {
                        BookFormat::Html
                    },
                    chapters,
                    pdf_url: None,
                    source_note: format!("Loaded locally from {path_str}"),
                });
            }
        }
    }

    // 2. If PDF is the primary format (e.g. arXiv papers), return direct PDF URL
    if let Some(pdf) = item.formats.iter().find(|f| f.format == BookFormat::Pdf)
        && item
            .formats
            .iter()
            .all(|f| !matches!(f.format, BookFormat::Epub | BookFormat::Txt | BookFormat::Html))
    {
        return Ok(BookContent {
            title: item.title.clone(),
            authors: item.authors.clone(),
            format: BookFormat::Pdf,
            chapters: vec![BookChapter {
                title: "Abstract".into(),
                paragraphs: vec![
                    item.description
                        .clone()
                        .unwrap_or_else(|| "Open PDF view or download locally.".into()),
                ],
            }],
            pdf_url: Some(pdf.url.clone()),
            source_note: "Direct Open-Access PDF".into(),
        });
    }

    // 3. Stream EPUB -> TXT -> HTML in priority order
    if let Some(epub) = item.formats.iter().find(|f| f.format == BookFormat::Epub)
        && let Ok(resp) = client.get(&epub.url).send().await
        && resp.status().is_success()
        && let Ok(bytes) = resp.bytes().await
        && let Ok(chapters) = parse_epub_bytes(&bytes)
        && !chapters.is_empty()
    {
        return Ok(BookContent {
            title: item.title.clone(),
            authors: item.authors.clone(),
            format: BookFormat::Epub,
            chapters,
            pdf_url: None,
            source_note: "Streamed EPUB edition".into(),
        });
    }

    if let Some(txt) = item.formats.iter().find(|f| f.format == BookFormat::Txt)
        && let Ok(resp) = client.get(&txt.url).send().await
        && resp.status().is_success()
        && let Ok(raw) = resp.text().await
    {
        let chapters = split_plain_text_chapters(&raw);
        if !chapters.is_empty() {
            return Ok(BookContent {
                title: item.title.clone(),
                authors: item.authors.clone(),
                format: BookFormat::Txt,
                chapters,
                pdf_url: None,
                source_note: "Streamed Plain Text edition".into(),
            });
        }
    }

    if let Some(html) = item.formats.iter().find(|f| f.format == BookFormat::Html)
        && let Ok(resp) = client.get(&html.url).send().await
        && resp.status().is_success()
        && let Ok(raw) = resp.text().await
    {
        let chapters = split_html_chapters(&raw);
        if !chapters.is_empty() {
            return Ok(BookContent {
                title: item.title.clone(),
                authors: item.authors.clone(),
                format: BookFormat::Html,
                chapters,
                pdf_url: None,
                source_note: "Streamed HTML edition".into(),
            });
        }
    }

    if let Some(pdf) = item.formats.iter().find(|f| f.format == BookFormat::Pdf) {
        return Ok(BookContent {
            title: item.title.clone(),
            authors: item.authors.clone(),
            format: BookFormat::Pdf,
            chapters: vec![BookChapter {
                title: "Overview".into(),
                paragraphs: vec![
                    item.description
                        .clone()
                        .unwrap_or_else(|| "This edition is available in PDF format.".into()),
                ],
            }],
            pdf_url: Some(pdf.url.clone()),
            source_note: "Open-Access PDF".into(),
        });
    }

    Err("No readable EPUB, TXT, HTML, or PDF stream was reachable for this title.".into())
}

/// Parses an EPUB ZIP archive into clean navigable chapters & paragraphs.
pub fn parse_epub_bytes(bytes: &[u8]) -> Result<Vec<BookChapter>, String> {
    let cursor = Cursor::new(bytes);
    let mut archive = zip::ZipArchive::new(cursor).map_err(|e| format!("Invalid EPUB ZIP: {e}"))?;

    let container_xml = read_zip_text(&mut archive, "META-INF/container.xml")?;
    let opf_path = extract_rootfile_path(&container_xml)
        .ok_or_else(|| "EPUB container.xml missing rootfile".to_string())?;
    let opf_dir = opf_path
        .rsplit_once('/')
        .map(|(dir, _)| format!("{dir}/"))
        .unwrap_or_default();

    let opf_xml = read_zip_text(&mut archive, &opf_path)?;
    let (manifest, spine) = parse_opf(&opf_xml);

    let mut chapters = Vec::new();
    for (idx, idref) in spine.into_iter().take(120).enumerate() {
        let Some(href) = manifest.get(&idref) else {
            continue;
        };
        let full_path = format!("{opf_dir}{}", href.trim_start_matches('/'));
        let Ok(xhtml) = read_zip_text(&mut archive, &full_path) else {
            continue;
        };
        let (title, paragraphs) = extract_xhtml_chapter(&xhtml, idx + 1);
        if paragraphs.iter().map(String::len).sum::<usize>() >= 40 {
            chapters.push(BookChapter { title, paragraphs });
        }
    }

    Ok(chapters)
}

fn read_zip_text<R: Read + std::io::Seek>(
    archive: &mut zip::ZipArchive<R>,
    name: &str,
) -> Result<String, String> {
    let mut file = archive
        .by_name(name)
        .map_err(|e| format!("Missing {name} in EPUB: {e}"))?;
    let mut out = String::new();
    file.read_to_string(&mut out)
        .map_err(|e| format!("Failed reading {name}: {e}"))?;
    Ok(out)
}

fn extract_rootfile_path(xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                if e.name().as_ref().ends_with(b"rootfile") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"full-path"
                            && let Ok(val) = attr.unescape_value()
                        {
                            return Some(val.to_string());
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }
    None
}

fn parse_opf(xml: &str) -> (HashMap<String, String>, Vec<String>) {
    let mut reader = Reader::from_str(xml);
    let mut manifest = HashMap::new();
    let mut spine = Vec::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) | Ok(Event::Empty(e)) => {
                let name = e.name();
                if name.as_ref().ends_with(b"item") {
                    let mut id = None;
                    let mut href = None;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"id" {
                            id = attr.unescape_value().ok().map(|v| v.to_string());
                        } else if attr.key.as_ref() == b"href" {
                            href = attr.unescape_value().ok().map(|v| v.to_string());
                        }
                    }
                    if let (Some(i), Some(h)) = (id, href) {
                        manifest.insert(i, h);
                    }
                } else if name.as_ref().ends_with(b"itemref") {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"idref"
                            && let Ok(val) = attr.unescape_value()
                        {
                            spine.push(val.to_string());
                        }
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
    }

    (manifest, spine)
}

fn extract_xhtml_chapter(xhtml: &str, index: usize) -> (String, Vec<String>) {
    let mut reader = Reader::from_str(xhtml);
    reader.config_mut().trim_text(false);

    let mut heading = String::new();
    let mut in_heading = false;
    let mut skip_depth = 0usize;
    let mut current_para = String::new();
    let mut paragraphs = Vec::new();

    let flush_para = |buf: &mut String, list: &mut Vec<String>| {
        let cleaned = buf.split_whitespace().collect::<Vec<_>>().join(" ");
        if !cleaned.is_empty() {
            list.push(cleaned);
        }
        buf.clear();
    };

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();
                let local = tag.rsplit(':').next().unwrap_or(&tag);
                if matches!(local, "script" | "style" | "head" | "title" | "nav") {
                    skip_depth += 1;
                } else if skip_depth == 0 {
                    if matches!(local, "h1" | "h2" | "h3") {
                        flush_para(&mut current_para, &mut paragraphs);
                        in_heading = true;
                    } else if matches!(local, "p" | "div" | "blockquote" | "li") {
                        flush_para(&mut current_para, &mut paragraphs);
                    }
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_lowercase();
                let local = tag.rsplit(':').next().unwrap_or(&tag);
                if matches!(local, "script" | "style" | "head" | "title" | "nav") {
                    skip_depth = skip_depth.saturating_sub(1);
                } else if skip_depth == 0 {
                    if matches!(local, "h1" | "h2" | "h3") {
                        in_heading = false;
                        flush_para(&mut current_para, &mut paragraphs);
                    } else if matches!(local, "p" | "div" | "blockquote" | "li") {
                        flush_para(&mut current_para, &mut paragraphs);
                    }
                }
            }
            Ok(Event::Text(e)) if skip_depth == 0 => {
                let raw = String::from_utf8_lossy(e.as_ref());
                let txt = decode_entities(&raw);
                if in_heading && heading.is_empty() && !txt.trim().is_empty() {
                    heading = txt.split_whitespace().collect::<Vec<_>>().join(" ");
                }
                current_para.push_str(&txt);
                current_para.push(' ');
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
    }
    flush_para(&mut current_para, &mut paragraphs);

    let title = if heading.is_empty() {
        format!("Section {index}")
    } else {
        heading
    };
    (title, paragraphs)
}

pub fn split_html_chapters(html: &str) -> Vec<BookChapter> {
    let (title, paragraphs) = extract_xhtml_chapter(html, 1);
    if paragraphs.is_empty() {
        return Vec::new();
    }
    chunk_paragraphs(title, paragraphs, 45)
}

pub fn split_plain_text_chapters(raw: &str) -> Vec<BookChapter> {
    let normalized = raw.replace("\r\n", "\n");
    let mut chapters = Vec::new();
    let mut current_title = "Beginning".to_string();
    let mut current_paras: Vec<String> = Vec::new();

    for block in normalized.split("\n\n") {
        let cleaned = block.split_whitespace().collect::<Vec<_>>().join(" ");
        if cleaned.is_empty() {
            continue;
        }
        let upper = cleaned.to_uppercase();
        let looks_like_heading = cleaned.len() <= 72
            && (upper.starts_with("CHAPTER ")
                || upper.starts_with("BOOK ")
                || upper.starts_with("PART ")
                || upper.starts_with("LETTER "));
        if looks_like_heading && !current_paras.is_empty() {
            chapters.push(BookChapter {
                title: current_title,
                paragraphs: std::mem::take(&mut current_paras),
            });
            current_title = cleaned;
        } else {
            current_paras.push(cleaned);
        }
    }

    if !current_paras.is_empty() {
        chapters.push(BookChapter {
            title: current_title,
            paragraphs: current_paras,
        });
    }

    if chapters.len() == 1 && chapters[0].paragraphs.len() > 60 {
        let only = chapters.remove(0);
        return chunk_paragraphs(only.title, only.paragraphs, 45);
    }

    chapters.into_iter().take(120).collect()
}

fn chunk_paragraphs(base_title: String, paragraphs: Vec<String>, size: usize) -> Vec<BookChapter> {
    if paragraphs.len() <= size {
        return vec![BookChapter {
            title: base_title,
            paragraphs,
        }];
    }
    paragraphs
        .chunks(size)
        .enumerate()
        .map(|(i, chunk)| BookChapter {
            title: format!("Part {}", i + 1),
            paragraphs: chunk.to_vec(),
        })
        .collect()
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&mdash;", "—")
        .replace("&ndash;", "–")
        .replace("&hellip;", "…")
        .replace("&rsquo;", "’")
        .replace("&lsquo;", "‘")
        .replace("&rdquo;", "”")
        .replace("&ldquo;", "“")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// Lists image entries inside a local `.cbz` archive in natural sorted order.
pub fn list_cbz_image_entries(cbz_path: &Path) -> Result<Vec<String>, String> {
    let file = fs::File::open(cbz_path).map_err(|e| format!("Failed to open CBZ: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Invalid CBZ archive: {e}"))?;
    let mut entries = Vec::new();
    for i in 0..archive.len() {
        if let Ok(entry) = archive.by_index(i) {
            if entry.is_dir() {
                continue;
            }
            let name = entry.name().to_string();
            let lower = name.to_lowercase();
            if lower.ends_with(".jpg")
                || lower.ends_with(".jpeg")
                || lower.ends_with(".png")
                || lower.ends_with(".webp")
                || lower.ends_with(".gif")
            {
                entries.push(name);
            }
        }
    }
    entries.sort();
    Ok(entries)
}

/// Reads a single image entry from a local `.cbz` archive with its MIME type.
pub fn read_cbz_entry_bytes(cbz_path: &Path, entry_name: &str) -> Result<(Vec<u8>, String), String> {
    let file = fs::File::open(cbz_path).map_err(|e| format!("Failed to open CBZ: {e}"))?;
    let mut archive = zip::ZipArchive::new(file).map_err(|e| format!("Invalid CBZ archive: {e}"))?;
    let mut entry = archive
        .by_name(entry_name)
        .map_err(|e| format!("Missing CBZ page {entry_name}: {e}"))?;
    let mut bytes = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Failed reading CBZ page: {e}"))?;
    let lower = entry_name.to_lowercase();
    let mime = if lower.ends_with(".png") {
        "image/png"
    } else if lower.ends_with(".webp") {
        "image/webp"
    } else if lower.ends_with(".gif") {
        "image/gif"
    } else {
        "image/jpeg"
    };
    Ok((bytes, mime.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn parses_real_in_memory_epub() {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let opts = SimpleFileOptions::default();
            z.start_file("META-INF/container.xml", opts).unwrap();
            z.write_all(
                br#"<?xml version="1.0"?>
                <container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
                  <rootfiles><rootfile full-path="OEBPS/content.opf"/></rootfiles>
                </container>"#,
            )
            .unwrap();
            z.start_file("OEBPS/content.opf", opts).unwrap();
            z.write_all(
                br#"<package>
                  <manifest><item id="ch1" href="ch1.xhtml"/></manifest>
                  <spine><itemref idref="ch1"/></spine>
                </package>"#,
            )
            .unwrap();
            z.start_file("OEBPS/ch1.xhtml", opts).unwrap();
            z.write_all(
                br#"<html><body><h1>Chapter I</h1><p>Call me Ishmael. Some years ago&mdash;never mind how long precisely.</p></body></html>"#,
            )
            .unwrap();
            z.finish().unwrap();
        }

        let chapters = parse_epub_bytes(buf.get_ref()).unwrap();
        assert_eq!(chapters.len(), 1);
        assert_eq!(chapters[0].title, "Chapter I");
        assert!(chapters[0].paragraphs.iter().any(|p| p.contains("Call me Ishmael")));
    }
}
