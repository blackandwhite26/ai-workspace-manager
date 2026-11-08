use crate::error::CommandError;
use awm_core::clock::SystemClock;
use awm_core::repo::settings::Setting;
use awm_core::{service, Store};
use tauri::State;

#[tauri::command]
pub fn get_setting(key: String, store: State<'_, Store>) -> Result<Option<Setting>, CommandError> {
    Ok(service::settings::get(&store, &key)?)
}

#[tauri::command]
pub fn set_setting(
    key: String,
    value_json: String,
    store: State<'_, Store>,
) -> Result<Setting, CommandError> {
    Ok(service::settings::set(
        &store,
        &SystemClock,
        &key,
        &value_json,
    )?)
}
