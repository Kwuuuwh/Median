use crate::state::AppState;
use crate::windows::{launcher, main};
use anyhow::{Context, Result};
use tauri::WebviewWindow;
use tauri::WebviewWindowBuilder;
use tauri::{AppHandle, Manager};
use tauri_plugin_window_system::{WindowDescriptor, WindowGeometry, WindowRegistry};

pub const MAIN_LABEL: &str = "main";
pub const LAUNCHER_LABEL: &str = "launcher";

pub fn bootstrap(app: &AppHandle) -> Result<()> {
    let force_launcher =
        std::env::var("MEDIAN_FORCE_LAUNCHER").is_ok_and(|value| !value.is_empty());
    let dev_mode = app.state::<AppState>().dev_mode;

    if dev_mode && !force_launcher {
        create_main(app)?;
    } else {
        create_launcher(app)?;
    }
    Ok(())
}

pub fn create_main(app: &AppHandle) -> Result<WebviewWindow> {
    if let Some(existing) = app.get_webview_window(MAIN_LABEL) {
        return Ok(existing);
    }
    let window = build_from_config(app, MAIN_LABEL)?;
    main::attach_lifecycle(app, &window);
    restore_geometry(app, &window);
    sync_registry(app, &window);
    Ok(window)
}

pub fn create_launcher(app: &AppHandle) -> Result<WebviewWindow> {
    if let Some(existing) = app.get_webview_window(LAUNCHER_LABEL) {
        return Ok(existing);
    }
    let window = build_from_config(app, LAUNCHER_LABEL)?;
    tracing::info!("launcher window created");
    launcher::attach_lifecycle(app, &window);
    sync_registry(app, &window);
    Ok(window)
}

pub fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(MAIN_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

pub fn close_launcher(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LAUNCHER_LABEL) {
        let _ = window.close();
    }
}

pub fn main_visible(app: &AppHandle) -> bool {
    app.get_webview_window(MAIN_LABEL)
        .and_then(|window| window.is_visible().ok())
        .unwrap_or(false)
}

fn build_from_config(app: &AppHandle, label: &str) -> Result<WebviewWindow> {
    let config = app
        .config()
        .app
        .windows
        .iter()
        .find(|window| window.label == label)
        .with_context(|| format!("window '{label}' is missing in tauri.conf.json"))?;
    let webview_dir = app.state::<AppState>().paths.webview.clone();
    let window = WebviewWindowBuilder::from_config(app, config)?
        .data_directory(webview_dir)
        .build()?;
    Ok(window)
}

pub(crate) fn sync_registry(app: &AppHandle, window: &WebviewWindow) {
    let Some(registry) = app.try_state::<WindowRegistry>() else {
        return;
    };
    let descriptor = WindowDescriptor {
        label: window.label().to_string(),
        url: window.url().map(|url| url.to_string()).unwrap_or_default(),
        parent: None,
        title: window.title().ok(),
        geometry: current_geometry(window),
    };
    if let Err(error) = registry.upsert_live_window(descriptor) {
        tracing::warn!(%error, label = window.label(), "window registry sync failed");
    }
}

pub(crate) fn remember_geometry(app: &AppHandle, label: &str) {
    let Some(registry) = app.try_state::<WindowRegistry>() else {
        return;
    };
    let Some(window) = app.get_webview_window(label) else {
        return;
    };
    let Some(geometry) = current_geometry(&window) else {
        return;
    };
    if let Err(error) = registry.remember_geometry(label, geometry) {
        tracing::warn!(%error, label, "geometry persist failed");
    }
}

fn restore_geometry(app: &AppHandle, window: &WebviewWindow) {
    let Some(registry) = app.try_state::<WindowRegistry>() else {
        return;
    };
    let Some(geometry) = registry.restore_geometry(window.label()) else {
        return;
    };
    let _ = window.set_position(tauri::PhysicalPosition::new(
        geometry.x as i32,
        geometry.y as i32,
    ));
    let _ = window.set_size(tauri::PhysicalSize::new(
        geometry.width as u32,
        geometry.height as u32,
    ));
}

fn current_geometry(window: &WebviewWindow) -> Option<WindowGeometry> {
    let position = window.outer_position().ok()?;
    let size = window.outer_size().ok()?;
    Some(WindowGeometry {
        x: position.x as f64,
        y: position.y as f64,
        width: size.width as f64,
        height: size.height as f64,
    })
}
