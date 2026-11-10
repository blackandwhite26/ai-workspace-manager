use crate::error::CommandError;
use awm_core::clock::SystemClock;
use awm_core::repo::workspaces::Workspace;
use awm_core::service::workspaces::{self, RegisterInput, UpdateInput};
use awm_core::Store;
use tauri::State;

#[tauri::command]
pub fn list_workspaces(store: State<'_, Store>) -> Result<Vec<Workspace>, CommandError> {
    Ok(workspaces::list(&store)?)
}

#[tauri::command]
pub fn register_workspace(
    input: RegisterInput,
    store: State<'_, Store>,
) -> Result<Workspace, CommandError> {
    Ok(workspaces::register(&store, &SystemClock, input)?)
}

#[tauri::command]
pub fn update_workspace(
    id: String,
    input: UpdateInput,
    store: State<'_, Store>,
) -> Result<Workspace, CommandError> {
    Ok(workspaces::update(&store, &SystemClock, &id, input)?)
}

#[tauri::command]
pub fn get_workspace_detail(
    id: String,
    store: State<'_, Store>,
) -> Result<workspaces::WorkspaceDetail, CommandError> {
    Ok(workspaces::detail(&store, &id)?)
}

#[tauri::command]
pub fn set_workspace_enabled(
    id: String,
    enabled: bool,
    store: State<'_, Store>,
) -> Result<Workspace, CommandError> {
    Ok(workspaces::set_enabled(&store, &SystemClock, &id, enabled)?)
}

#[tauri::command]
pub fn archive_workspace(id: String, store: State<'_, Store>) -> Result<(), CommandError> {
    Ok(workspaces::archive(&store, &SystemClock, &id)?)
}
