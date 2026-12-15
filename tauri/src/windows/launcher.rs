use anyhow::Result;
use std::path::Path;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder, WindowEvent};

pub fn create(app: &AppHandle, webview_dir: &Path) -> Result<WebviewWindow> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "launcher")
        .expect("Окно 'launcher' не найдено в tauri.conf.json");

    let window = WebviewWindowBuilder::from_config(app, config)?
        .data_directory(webview_dir.to_path_buf())
        .build()?;

    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            let main_visible = handle
                .get_webview_window("main")
                .and_then(|window| window.is_visible().ok())
                .unwrap_or(false);
            if !main_visible {
                handle.exit(0);
            }
        }
    });

    Ok(window)
}
