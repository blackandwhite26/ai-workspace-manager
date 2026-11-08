use crate::error::CommandError;
use awm_core::{CoreResult, Store};
use serde::Serialize;
use tauri::State;

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub app_version: String,
    pub schema_version: u32,
    pub database_path: String,
}

pub(crate) fn build_info(app_version: &str, store: &Store) -> CoreResult<AppInfo> {
    let info = store.info()?;
    Ok(AppInfo {
        app_version: app_version.to_owned(),
        schema_version: info.schema_version,
        database_path: info.database_path.to_string_lossy().into_owned(),
    })
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle, store: State<'_, Store>) -> Result<AppInfo, CommandError> {
    Ok(build_info(&app.package_info().version.to_string(), &store)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_version_schema_and_path() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path()).unwrap();
        let info = build_info("1.2.3", &store).unwrap();
        assert_eq!(info.app_version, "1.2.3");
        assert_eq!(info.schema_version, awm_core::migrations::latest_version());
        assert!(info.database_path.ends_with("awm.db"));
    }

    #[test]
    fn errors_carry_a_stable_code() {
        let err: CommandError = awm_core::CoreError::SchemaTooNew {
            found: 9,
            supported: 1,
        }
        .into();
        assert_eq!(err.code, "schema_too_new");
        assert!(err.message.contains("newer"));
    }
}
