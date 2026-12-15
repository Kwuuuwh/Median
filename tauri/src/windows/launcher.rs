use crate::windows::manager;
use tauri::{AppHandle, WebviewWindow, WindowEvent};

pub fn attach_lifecycle(app: &AppHandle, window: &WebviewWindow) {
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event {
            tracing::info!("launcher close requested");
            if !manager::main_visible(&handle) {
                tracing::info!("main is hidden, exiting app");
                handle.exit(0);
            }
        }
    });
}
