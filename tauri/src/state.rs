use median_app::data::DataService;
use median_app::paths::AppPaths;
use median_app::settings::SettingsService;
use median_app::update::UpdateService;
use std::sync::Arc;

pub struct AppState {
    pub dev_mode: bool,
    pub paths: AppPaths,
    pub settings: SettingsService,
    pub update: Arc<UpdateService>,
    pub data: Arc<DataService>,
}
