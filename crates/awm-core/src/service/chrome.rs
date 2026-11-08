use crate::chrome::discovery::{
    detect_executable, detect_user_data_dir, ChromeExecutable, UserDataDir,
};
use crate::chrome::env::Environment;
use crate::chrome::launch::{launch, plan_launch, ProcessRunner};
use crate::chrome::local_state::{scan_profiles, ChromeProfile};
use crate::chrome::ChromeError;
use crate::clock::Clock;
use crate::error::{CoreError, CoreResult};
use crate::repo::settings;
use crate::repo::workspaces::{self, Workspace};
use crate::store::Store;
use crate::validation::ValidationError;
use serde::{Deserialize, Serialize};
use std::path::Path;

const KEY_EXECUTABLE: &str = "chrome.executable";
const KEY_USER_DATA_DIR: &str = "chrome.user_data_dir";
const MAX_PATH_LEN: usize = 520;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Problem {
    pub code: &'static str,
    pub message: String,
}

impl From<&ChromeError> for Problem {
    fn from(e: &ChromeError) -> Self {
        Problem {
            code: e.code(),
            message: e.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceRef {
    pub id: String,
    pub name: String,
    pub provider_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileEntry {
    #[serde(flatten)]
    pub profile: ChromeProfile,
    /// The workspace this profile is registered as, if any.
    pub workspace: Option<WorkspaceRef>,
}

/// A registered workspace whose Chrome profile no longer exists.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MissingProfile {
    pub workspace_id: String,
    pub workspace_name: String,
    pub chrome_profile_directory: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeStatus {
    pub executable: Option<ChromeExecutable>,
    pub executable_problem: Option<Problem>,
    pub user_data_dir: Option<UserDataDir>,
    pub user_data_problem: Option<Problem>,
    pub profiles: Vec<ProfileEntry>,
    pub missing_profiles: Vec<MissingProfile>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromePaths {
    pub executable: Option<String>,
    pub user_data_dir: Option<String>,
}

fn trusted_path(conn: &rusqlite::Connection, key: &str) -> CoreResult<Option<String>> {
    // Values that arrived through an import stay unused until the user confirms them.
    Ok(settings::get(conn, key)?
        .filter(|s| s.trust == "local")
        .and_then(|s| serde_json::from_str::<String>(&s.value_json).ok()))
}

pub fn get_paths(store: &Store) -> CoreResult<ChromePaths> {
    store.with_conn(|c| {
        Ok(ChromePaths {
            executable: trusted_path(c, KEY_EXECUTABLE)?,
            user_data_dir: trusted_path(c, KEY_USER_DATA_DIR)?,
        })
    })
}

fn check_path(
    value: &Option<String>,
    field: &'static str,
) -> Result<Option<String>, ValidationError> {
    match value.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(p) if p.len() > MAX_PATH_LEN => Err(ValidationError {
            field,
            reason: "is too long",
        }),
        Some(p) if p.chars().any(char::is_control) => Err(ValidationError {
            field,
            reason: "must not contain control characters",
        }),
        Some(p) => Ok(Some(p.to_owned())),
    }
}

/// Saves or clears (None or empty) the user-chosen Chrome locations.
pub fn set_paths(store: &Store, clock: &dyn Clock, paths: &ChromePaths) -> CoreResult<()> {
    let exe = check_path(&paths.executable, "Chrome executable")?;
    let dir = check_path(&paths.user_data_dir, "user data directory")?;
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        for (key, value) in [(KEY_EXECUTABLE, exe), (KEY_USER_DATA_DIR, dir)] {
            match value {
                Some(v) => settings::upsert(
                    &tx,
                    key,
                    &serde_json::to_string(&v).expect("string serializes"),
                    "local",
                    &now,
                )?,
                None => settings::delete(&tx, key)?,
            }
        }
        tx.commit()?;
        Ok(())
    })
}

/// Everything the Profiles page needs: Chrome location, discovered profiles joined with the
/// registered workspaces, and registered workspaces whose profile has disappeared.
pub fn status(store: &Store, env: &dyn Environment) -> CoreResult<ChromeStatus> {
    let (paths, registered) = store.with_conn(|c| {
        Ok((
            ChromePaths {
                executable: trusted_path(c, KEY_EXECUTABLE)?,
                user_data_dir: trusted_path(c, KEY_USER_DATA_DIR)?,
            },
            workspaces::list_active(c)?,
        ))
    })?;

    let (executable, executable_problem) =
        match detect_executable(env, paths.executable.as_deref().map(Path::new)) {
            Ok(e) => (Some(e), None),
            Err(e) => (None, Some(Problem::from(&e))),
        };

    let mut status = ChromeStatus {
        executable,
        executable_problem,
        user_data_dir: None,
        user_data_problem: None,
        profiles: vec![],
        missing_profiles: vec![],
        warnings: vec![],
    };

    let user_data = match detect_user_data_dir(env, paths.user_data_dir.as_deref().map(Path::new)) {
        Ok(u) => u,
        Err(e) => {
            status.user_data_problem = Some(Problem::from(&e));
            return Ok(status);
        }
    };
    status.user_data_dir = Some(user_data.clone());

    match scan_profiles(env, &user_data) {
        Err(e) => status.user_data_problem = Some(Problem::from(&e)),
        Ok(scan) => {
            status.warnings = scan.warnings;
            status.missing_profiles = registered
                .iter()
                .filter(|w| {
                    !scan
                        .profiles
                        .iter()
                        .any(|p| p.directory == w.chrome_profile_directory && p.exists_on_disk)
                })
                .map(|w| MissingProfile {
                    workspace_id: w.id.clone(),
                    workspace_name: w.name.clone(),
                    chrome_profile_directory: w.chrome_profile_directory.clone(),
                })
                .collect();
            status.profiles = scan
                .profiles
                .into_iter()
                .map(|profile| {
                    let workspace = registered
                        .iter()
                        .find(|w| w.chrome_profile_directory == profile.directory)
                        .map(to_ref);
                    ProfileEntry { profile, workspace }
                })
                .collect();
        }
    }
    Ok(status)
}

fn to_ref(w: &Workspace) -> WorkspaceRef {
    WorkspaceRef {
        id: w.id.clone(),
        name: w.name.clone(),
        provider_id: w.provider_id.clone(),
    }
}

/// Opens an existing Chrome profile with its existing user data directory.
pub fn launch_profile(
    store: &Store,
    env: &dyn Environment,
    runner: &dyn ProcessRunner,
    profile_directory: &str,
) -> CoreResult<()> {
    let paths = get_paths(store)?;
    let exe = detect_executable(env, paths.executable.as_deref().map(Path::new))
        .map_err(CoreError::from)?;
    let user_data = detect_user_data_dir(env, paths.user_data_dir.as_deref().map(Path::new))
        .map_err(CoreError::from)?;
    let plan = plan_launch(env, &exe, &user_data, profile_directory)?;
    launch(runner, &plan)?;
    Ok(())
}
