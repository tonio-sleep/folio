pub mod cli;
pub mod commands;

use commands::AppState;
use fl_library::LibraryStore;
use fl_sources::SourceClient;
use std::path::PathBuf;

pub fn build_state() -> AppState {
    let data_dir = dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Folio");
    let download_dir = dirs::download_dir()
        .unwrap_or_else(|| data_dir.join("Downloads"))
        .join("Folio");

    let store = LibraryStore::new(data_dir, download_dir)
        .expect("failed to initialize Folio library store");

    AppState {
        sources: SourceClient::new(),
        store,
    }
}

fn extract_query_url(uri: &str) -> Option<String> {
    let query = uri.split_once('?')?.1;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == "url"
        {
            return urlencoding::decode(v).ok().map(|s| s.into_owned());
        }
    }
    None
}

pub fn run() {
    let state = build_state();
    let img_sources = state.sources.clone();
    let img_store = state.store.clone();

    tauri::Builder::default()
        .manage(state)
        .register_asynchronous_uri_scheme_protocol("folio-img", move |_ctx, request, responder| {
            let sources = img_sources.clone();
            let store = img_store.clone();
            let uri_str = request.uri().to_string();

            tauri::async_runtime::spawn(async move {
                let Some(target) = extract_query_url(&uri_str) else {
                    let resp = tauri::http::Response::builder()
                        .status(400)
                        .body(Vec::new())
                        .unwrap();
                    responder.respond(resp);
                    return;
                };

                if !(target.starts_with("https://") || target.starts_with("http://")) {
                    let resp = tauri::http::Response::builder()
                        .status(403)
                        .body(Vec::new())
                        .unwrap();
                    responder.respond(resp);
                    return;
                }

                match store.fetch_or_cache_cover(sources.http(), &target).await {
                    Ok((bytes, mime)) => {
                        let resp = tauri::http::Response::builder()
                            .status(200)
                            .header("Content-Type", mime)
                            .header("Cache-Control", "public, max-age=86400")
                            .header("Access-Control-Allow-Origin", "*")
                            .body(bytes)
                            .unwrap();
                        responder.respond(resp);
                    }
                    Err(_) => {
                        let resp = tauri::http::Response::builder()
                            .status(404)
                            .body(Vec::new())
                            .unwrap();
                        responder.respond(resp);
                    }
                }
            });
        })
        .invoke_handler(tauri::generate_handler![
            commands::search_catalog,
            commands::get_manga_chapters,
            commands::get_manga_volumes,
            commands::get_chapter_pages,
            commands::load_book_content,
            commands::fetch_text_preview,
            commands::download_item,
            commands::download_chapter_cbz,
            commands::download_volume,
            commands::pick_download_folder,
            commands::open_path_in_explorer,
            commands::list_library,
            commands::toggle_favorite,
            commands::save_progress,
            commands::remove_library_item,
            commands::get_settings,
            commands::save_settings,
            commands::add_opds_feed,
            commands::remove_opds_feed,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Folio");
}
