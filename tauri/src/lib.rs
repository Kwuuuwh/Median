use median_app::paths::AppPaths;
use median_app::telemetry;
use tauri::{WebviewUrl, WebviewWindowBuilder};

pub fn run() {
    let paths = AppPaths::resolve().expect("failed to resolve Median directories");
    let (_telemetry_guard, _replay) =
        telemetry::init(&paths, env!("CARGO_PKG_VERSION")).expect("failed to init telemetry");

    tracing::info!(root = %&paths.root.display(), "median host initialized");

    let webview_dir = paths.webview.clone();

    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("Median")
                .data_directory(webview_dir)
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
