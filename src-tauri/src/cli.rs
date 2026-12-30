//! JSON-Lines command-line interface (`folio --cli <command>`) inspired by Lumina.

use fl_core::{MediaKind, SearchQuery, SortOrder, SourceId, group_chapters_by_volume};
use fl_library::LibraryStore;
use fl_sources::SourceClient;
use serde_json::json;

pub async fn run_cli(args: &[String], sources: &SourceClient, store: &LibraryStore) -> i32 {
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "version" => {
            println!("{}", json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }));
            0
        }
        "sources" => {
            let list: Vec<_> = SourceId::all_builtin()
                .iter()
                .map(|s| json!({ "id": s, "name": s.display_name() }))
                .collect();
            println!("{}", json!({ "ok": true, "sources": list }));
            0
        }
        "library" => match store.load_entries() {
            Ok(entries) => {
                println!("{}", json!({ "ok": true, "count": entries.len(), "entries": entries }));
                0
            }
            Err(e) => {
                println!("{}", json!({ "ok": false, "error": { "code": "library_read", "message": e.to_string() } }));
                1
            }
        },
        "search" => {
            let query_text = args.get(1).cloned().unwrap_or_default();
            let mut kind = None;
            let mut limit = 16u32;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--kind" if i + 1 < args.len() => {
                        kind = match args[i + 1].as_str() {
                            "book" => Some(MediaKind::Book),
                            "manga" => Some(MediaKind::Manga),
                            "paper" => Some(MediaKind::Paper),
                            _ => None,
                        };
                        i += 2;
                    }
                    "--limit" if i + 1 < args.len() => {
                        limit = args[i + 1].parse().unwrap_or(16);
                        i += 2;
                    }
                    _ => i += 1,
                }
            }
            let settings = store.load_settings().unwrap_or_default();
            let res = sources
                .search(
                    &SearchQuery {
                        q: query_text,
                        kind,
                        sources: vec![],
                        sort: SortOrder::Relevance,
                        language: None,
                        page: 1,
                        limit,
                        content_ratings: settings.content_ratings.clone(),
                    },
                    &settings.opds_feeds,
                )
                .await;
            println!("{}", json!({ "ok": true, "result": res }));
            0
        }
        "chapters" | "volumes" => {
            let Some(manga_id) = args.get(1) else {
                println!("{}", json!({ "ok": false, "error": { "code": "missing_arg", "message": "Usage: folio --cli volumes <mangadex-id> [lang]" } }));
                return 2;
            };
            let lang = args.get(2).map(String::as_str).or(Some("en"));
            let settings = store.load_settings().unwrap_or_default();
            match sources
                .get_manga_chapters(manga_id, lang, 500, true, &settings.content_ratings)
                .await
            {
                Ok(chapters) => {
                    if cmd == "volumes" {
                        let vols = group_chapters_by_volume(chapters, false);
                        println!("{}", json!({ "ok": true, "volumeCount": vols.len(), "volumes": vols }));
                    } else {
                        println!("{}", json!({ "ok": true, "count": chapters.len(), "chapters": chapters }));
                    }
                    0
                }
                Err(e) => {
                    println!("{}", json!({ "ok": false, "error": { "code": "chapters_failed", "message": e } }));
                    1
                }
            }
        }
        "help" | _ => {
            println!(
                "{}",
                json!({
                    "ok": true,
                    "commands": [
                        { "name": "search", "usage": "folio --cli search <query> [--kind book|manga|paper] [--limit 16]" },
                        { "name": "volumes", "usage": "folio --cli volumes <mangadex-id> [lang]" },
                        { "name": "chapters", "usage": "folio --cli chapters <mangadex-id> [lang]" },
                        { "name": "library", "usage": "folio --cli library" },
                        { "name": "sources", "usage": "folio --cli sources" },
                        { "name": "version", "usage": "folio --cli version" }
                    ]
                })
            );
            0
        }
    }
}
