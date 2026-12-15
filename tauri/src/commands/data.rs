use median_app::data;
use median_protocol::data::DataInfoSnapshot;

#[tauri::command]
#[specta::specta]
pub fn get_data_info() -> DataInfoSnapshot {
    data::snapshot()
}
