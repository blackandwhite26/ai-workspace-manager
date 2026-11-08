use super::env::Environment;
use super::ChromeError;
use serde::Serialize;
use std::path::{Path, PathBuf};

/// File names accepted for a user-chosen executable. Anything else is refused.
const ACCEPTED_NAMES: [&str; 4] = [
    "chrome.exe",
    "chrome",
    "google-chrome",
    "google-chrome-stable",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutableSource {
    Custom,
    LocalAppData,
    ProgramFiles,
    ProgramFilesX86,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeExecutable {
    pub path: String,
    pub source: ExecutableSource,
}

fn application_dir(base: &str) -> PathBuf {
    PathBuf::from(base)
        .join("Google")
        .join("Chrome")
        .join("Application")
        .join("chrome.exe")
}

/// Default install locations in priority order. These are candidates, never assumptions.
pub fn candidate_paths(env: &dyn Environment) -> Vec<(PathBuf, ExecutableSource)> {
    [
        ("LOCALAPPDATA", ExecutableSource::LocalAppData),
        ("PROGRAMFILES", ExecutableSource::ProgramFiles),
        ("PROGRAMFILES(X86)", ExecutableSource::ProgramFilesX86),
    ]
    .into_iter()
    .filter_map(|(var, source)| env.var(var).map(|base| (application_dir(&base), source)))
    .collect()
}

fn path_string(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

/// A user-chosen path wins and is never silently replaced: if it is wrong, say so.
pub fn detect_executable(
    env: &dyn Environment,
    custom: Option<&Path>,
) -> Result<ChromeExecutable, ChromeError> {
    if let Some(path) = custom {
        let name_ok = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| ACCEPTED_NAMES.iter().any(|a| a.eq_ignore_ascii_case(n)));
        if !name_ok {
            return Err(ChromeError::CustomExecutableInvalid(
                "the file must be named chrome.exe".into(),
            ));
        }
        if !env.is_file(path) {
            return Err(ChromeError::CustomExecutableInvalid(
                "the file does not exist".into(),
            ));
        }
        return Ok(ChromeExecutable {
            path: path_string(path),
            source: ExecutableSource::Custom,
        });
    }

    let candidates = candidate_paths(env);
    for (path, source) in &candidates {
        if env.is_file(path) {
            return Ok(ChromeExecutable {
                path: path_string(path),
                source: *source,
            });
        }
    }
    let searched = if candidates.is_empty() {
        "no standard install location could be determined".to_owned()
    } else {
        candidates
            .iter()
            .map(|(p, _)| path_string(p))
            .collect::<Vec<_>>()
            .join("; ")
    };
    Err(ChromeError::NotInstalled { searched })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UserDataDir {
    pub path: String,
    pub local_state: String,
    pub is_custom: bool,
}

pub fn default_user_data_dir(env: &dyn Environment) -> Option<PathBuf> {
    env.var("LOCALAPPDATA").map(|base| {
        PathBuf::from(base)
            .join("Google")
            .join("Chrome")
            .join("User Data")
    })
}

pub fn detect_user_data_dir(
    env: &dyn Environment,
    custom: Option<&Path>,
) -> Result<UserDataDir, ChromeError> {
    let (dir, is_custom) = match custom {
        Some(p) => (p.to_path_buf(), true),
        None => (
            default_user_data_dir(env).ok_or(ChromeError::UserDataDirNotFound)?,
            false,
        ),
    };
    if !env.is_dir(&dir) {
        return Err(ChromeError::UserDataDirMissing(path_string(&dir)));
    }
    let local_state = dir.join("Local State");
    if !env.is_file(&local_state) {
        return Err(ChromeError::LocalStateMissing(path_string(&dir)));
    }
    Ok(UserDataDir {
        path: path_string(&dir),
        local_state: path_string(&local_state),
        is_custom,
    })
}
