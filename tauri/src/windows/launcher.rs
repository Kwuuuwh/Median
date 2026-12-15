use crate::windows::manager;
use tauri::{AppHandle, WebviewWindow, WindowEvent};

pub fn attach_lifecycle(app: &AppHandle, window: &WebviewWindow) {
    let handle = app.clone();
    window.on_window_event(move |event| {
        if let WindowEvent::CloseRequested { .. } = event
            && !manager::main_visible(&handle)
        {
            handle.exit(0);
        }
    });
}
