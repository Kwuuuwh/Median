use anyhow::Result;
use std::path::Path;
use tauri::{AppHandle, Manager, WebviewWindow, WebviewWindowBuilder};

pub fn create(app: &AppHandle, webview_dir: &Path) -> Result<WebviewWindow> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == "main")
        .expect("Окно 'main' не найдено в tauri.conf.json");

    let window = WebviewWindowBuilder::from_config(app, config)?
        .data_directory(webview_dir.to_path_buf())
        .build()?;
    Ok(window)
}

pub fn show(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}
