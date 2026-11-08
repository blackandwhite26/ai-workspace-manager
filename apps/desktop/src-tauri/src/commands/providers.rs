use crate::error::CommandError;
use awm_core::repo::providers::Provider;
use awm_core::{service, Store};
use tauri::State;

#[tauri::command]
pub fn list_providers(store: State<'_, Store>) -> Result<Vec<Provider>, CommandError> {
    Ok(service::providers::list(&store)?)
}
