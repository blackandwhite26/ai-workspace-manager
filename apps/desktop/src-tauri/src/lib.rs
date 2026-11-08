mod commands;
mod error;

use awm_core::Store;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // Database lives in the per-user app data directory (never next to the executable).
            let data_dir = app.path().app_data_dir()?;
            let store = Store::open(&data_dir).map_err(|e| e.to_string())?;
            app.manage(store);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![commands::app::app_info])
        .run(tauri::generate_context!())
        .expect("error while running AI Workspace Manager");
}
