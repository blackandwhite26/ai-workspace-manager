mod commands;
mod error;

use awm_core::Store;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            // A logging failure must never stop the app from starting.
            if let Ok(log_dir) = app.path().app_log_dir() {
                let _ = awm_core::logging::init(&log_dir);
            }

            // Database lives in the per-user app data directory (never next to the executable).
            let data_dir = app.path().app_data_dir()?;
            let store = Store::open(&data_dir).map_err(|e| e.to_string())?;
            tracing::info!(
                schema_version = store.info().map(|i| i.schema_version).unwrap_or(0),
                "database ready"
            );

            // Sample data for UI work. Debug builds only, and only when asked for explicitly.
            #[cfg(debug_assertions)]
            if std::env::var("AWM_SEED_DEV").as_deref() == Ok("1") {
                match awm_core::fixtures::seed_dev(&store, &awm_core::clock::SystemClock) {
                    Ok(report) => tracing::info!(?report, "seeded development data"),
                    Err(e) => tracing::warn!(error = %e, "development seed skipped"),
                }
            }

            app.manage(store);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::app::app_info,
            commands::providers::list_providers,
            commands::settings::get_setting,
            commands::settings::set_setting,
            commands::chrome::get_chrome_status,
            commands::chrome::get_chrome_paths,
            commands::chrome::set_chrome_paths,
            commands::chrome::launch_chrome_profile,
            commands::workspaces::list_workspaces,
            commands::workspaces::register_workspace,
            commands::workspaces::update_workspace,
            commands::workspaces::get_workspace_detail,
            commands::workspaces::set_workspace_enabled,
            commands::workspaces::archive_workspace,
            commands::projects::list_projects,
            commands::projects::get_project,
            commands::projects::create_project,
            commands::projects::update_project,
            commands::projects::set_project_status,
            commands::projects::restore_project,
            commands::projects::delete_project,
            commands::projects::set_active_project,
            commands::projects::get_project_overview,
            commands::projects::get_project_history,
            commands::projects::get_handoff_context,
            commands::projects::list_notes,
            commands::projects::create_note,
            commands::projects::update_note,
            commands::projects::delete_note,
        ])
        .run(tauri::generate_context!())
        .expect("error while running AI Workspace Manager");
}
