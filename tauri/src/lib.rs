pub mod autostart;
pub mod commands;
mod error;
mod events;
mod state;
mod tray;
mod windows;

use anyhow::{Context, Result};
use median_app::data::DataService;
use median_app::update::UpdateService;
use median_app::{paths::AppPaths, settings::SettingsService, telemetry};
use state::AppState;
use std::sync::Arc;
use tauri::Manager;

pub fn run() -> Result<()> {
    let _ = dotenvy::dotenv();

    let paths = AppPaths::resolve()?;
    let _telemetry_guard = telemetry::init(&paths)?;

    tracing::info!(root = %paths.root.display(), "median host initialized");

    let dev_mode = cfg!(debug_assertions)
        || std::env::var("MEDIAN_DEV_CHANNEL").is_ok_and(|value| !value.is_empty());
    let settings = SettingsService::new(&paths.storage, dev_mode);
    settings.load().context("failed to load settings")?;

    let update = Arc::new(UpdateService::new(paths.clone()));
    let data = Arc::new(DataService::new(&paths));
    if let Some(pending) = update.recover() {
        tracing::info!(r = pending.r, "unfinished update found, staging kept");
    }
    let app_state = AppState {
        dev_mode,
        paths,
        settings,
        update,
        data,
    };

    let builder = commands::specta_builder();

    #[cfg(debug_assertions)]
    builder
        .export(
            // artifact sizes stay below 2^53, safe as a TS number
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::Number),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../apps/window/src/shared/ipc/bindings.ts"
            ),
        )
        .map_err(|error| anyhow::anyhow!("failed to export bindings: {error}"))?;

    tauri::Builder::default()
        .plugin(tauri_plugin_window_system::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec![]),
        ))
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            app.manage(app_state);

            if app
                .state::<AppState>()
                .settings
                .snapshot()
                .settings
                .launch_on_startup
            {
                autostart::sync(app.handle(), true);
            }

            windows::manager::bootstrap(app.handle())?;
            tray::init(app.handle())?;

            Ok(())
        })
        .run(tauri::generate_context!())?;

    Ok(())
}
