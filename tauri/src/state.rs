use std::sync::Arc;

use median_app::{settings::SettingsService, update::UpdateService};

pub struct AppState {
    pub settings: SettingsService,
    pub update: Arc<UpdateService>,
}
