use crate::error::CommandError;
use awm_core::chrome::env::SystemEnvironment;
use awm_core::chrome::launch::SystemRunner;
use awm_core::clock::SystemClock;
use awm_core::service::chrome::{self, ChromePaths, ChromeStatus};
use awm_core::Store;
use tauri::State;

#[tauri::command]
pub fn get_chrome_status(store: State<'_, Store>) -> Result<ChromeStatus, CommandError> {
    Ok(chrome::status(&store, &SystemEnvironment)?)
}

#[tauri::command]
pub fn get_chrome_paths(store: State<'_, Store>) -> Result<ChromePaths, CommandError> {
    Ok(chrome::get_paths(&store)?)
}

#[tauri::command]
pub fn set_chrome_paths(paths: ChromePaths, store: State<'_, Store>) -> Result<(), CommandError> {
    Ok(chrome::set_paths(&store, &SystemClock, &paths)?)
}

#[tauri::command]
pub fn launch_chrome_profile(
    profile_directory: String,
    store: State<'_, Store>,
) -> Result<(), CommandError> {
    tracing::info!(profile = %profile_directory, "launching Chrome profile");
    Ok(chrome::launch_profile(
        &store,
        &SystemEnvironment,
        &SystemRunner,
        &profile_directory,
    )?)
}
