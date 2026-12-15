use crate::state::AppState;
use crate::windows::manager;
use tauri::{AppHandle, Manager, WebviewWindow, WindowEvent};

pub fn attach_lifecycle(app: &AppHandle, window: &WebviewWindow) {
    let handle = app.clone();
    window.on_window_event(move |event| match event {
        WindowEvent::CloseRequested { api, .. } => {
            manager::remember_geometry(&handle, manager::MAIN_LABEL);
            let close_to_tray = handle
                .try_state::<AppState>()
                .map(|state| state.settings.snapshot().settings.close_to_tray)
                .unwrap_or(true);
            if close_to_tray {
                api.prevent_close();
                if let Some(current) = handle.get_webview_window(manager::MAIN_LABEL) {
                    let _ = current.hide();
                }
            }
        }
        WindowEvent::Moved(_) | WindowEvent::Resized(_) => {
            manager::remember_geometry(&handle, manager::MAIN_LABEL);
        }
        _ => {}
    });
}
