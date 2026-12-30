#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("--cli") {
        let state = folio_lib::build_state();
        let rt = tokio::runtime::Runtime::new().expect("failed to start async runtime");
        let code = rt.block_on(folio_lib::cli::run_cli(
            &args[2..],
            &state.sources,
            &state.store,
        ));
        std::process::exit(code);
    }

    folio_lib::run();
}
