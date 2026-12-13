pub mod commands;
mod error;
mod events;
mod state;

use anyhow::{Context, Result};
use median_app::update::UpdateService;
use median_app::{paths::AppPaths, settings::SettingsService, telemetry};
use state::AppState;
use std::sync::Arc;
use tauri::{Manager, WebviewWindowBuilder};

pub fn run() -> Result<()> {
    let paths = AppPaths::resolve()?;
    let _telemetry_guard = telemetry::init(&paths)?;

    tracing::info!(root = %paths.root.display(), "median host initialized");

    let dev_channel = std::env::var("MEDIAN_DEV_CHANNEL").is_ok_and(|value| !value.is_empty());
    let settings = SettingsService::new(&paths.storage, dev_channel);
    settings.load().context("failed to load settings")?;

    let webview_dir = paths.webview.clone();
    let update = Arc::new(UpdateService::new(paths.clone()));
    if let Some(pending) = update.recover() {
        tracing::info!(r = pending.r, "unfinished update found, staging kept");
    }
    let app_state = AppState { settings, update };

    let builder = commands::specta_builder();

    #[cfg(debug_assertions)]
    builder
        .export(
            // u64 размеров артефактов всегда < 2^53, number безопасен
            specta_typescript::Typescript::default()
                .bigint(specta_typescript::BigIntExportBehavior::Number),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../apps/window/src/shared/ipc/bindings.ts"
            ),
        )
        .map_err(|error| anyhow::anyhow!("failed to export bindings: {error}"))?;

    tauri::Builder::default()
        .invoke_handler(builder.invoke_handler())
        .setup(move |app| {
            builder.mount_events(app);
            app.manage(app_state);

            let window_config = app
                .config()
                .app
                .windows
                .iter()
                .find(|w| w.label == "main")
                .expect("Окно 'main' не найдено в tauri.conf.json");

            WebviewWindowBuilder::from_config(app, window_config)?
                .data_directory(webview_dir)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())?;

    Ok(())
}
