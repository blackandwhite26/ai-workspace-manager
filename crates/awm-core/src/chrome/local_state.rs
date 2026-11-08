//! Parses Chrome's `Local State` JSON. The file is external data: nothing in it is trusted,
//! unknown fields are ignored and unexpected shapes degrade to warnings, never panics.
use super::env::Environment;
use super::{discovery::UserDataDir, ChromeError};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChromeProfile {
    /// Directory name inside the user data directory, for example `Profile 1`.
    pub directory: String,
    pub display_name: String,
    pub user_name: Option<String>,
    pub avatar_index: Option<u32>,
    pub is_last_used: bool,
    pub exists_on_disk: bool,
    /// Another profile has the same display name, so the UI should show the directory too.
    pub duplicate_display_name: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize)]
pub struct ProfileScan {
    pub profiles: Vec<ChromeProfile>,
    pub warnings: Vec<String>,
}

const MAX_TEXT: usize = 200;

fn clean_text(v: Option<&Value>) -> Option<String> {
    let s = v?.as_str()?.trim();
    if s.is_empty() || s.chars().any(char::is_control) {
        return None;
    }
    Some(s.chars().take(MAX_TEXT).collect())
}

/// Same rule as the database and the launcher: `Default` or `Profile <digits>`.
pub fn is_profile_directory(name: &str) -> bool {
    name == "Default"
        || name
            .strip_prefix("Profile ")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn avatar_index(v: Option<&Value>) -> Option<u32> {
    let s = v?.as_str()?;
    let digits: String = s
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    digits.parse().ok()
}

fn natural_key(dir: &str) -> (u32, u64) {
    match dir.strip_prefix("Profile ").and_then(|n| n.parse().ok()) {
        Some(n) => (1, n),
        None => (0, 0), // Default first
    }
}

/// Pure parsing. `on_disk` tells whether a profile directory exists.
pub fn parse_local_state(
    json: &str,
    on_disk: impl Fn(&str) -> bool,
) -> Result<ProfileScan, ChromeError> {
    let root: Value = serde_json::from_str(json).map_err(|_| ChromeError::LocalStateMalformed)?;
    let mut scan = ProfileScan::default();

    let Some(cache) = root
        .pointer("/profile/info_cache")
        .and_then(Value::as_object)
    else {
        scan.warnings
            .push("Chrome's Local State has no profile list.".into());
        return Ok(scan);
    };

    let last_used = root.pointer("/profile/last_used").and_then(Value::as_str);
    let mut seen: HashSet<String> = HashSet::new();
    let mut entries: Vec<(String, &Value)> = Vec::new();
    for (dir, info) in cache {
        if !is_profile_directory(dir) {
            scan.warnings.push(format!(
                "Ignored a profile with an unsupported directory name ({} characters).",
                dir.chars().count()
            ));
            continue;
        }
        if !seen.insert(dir.to_lowercase()) {
            scan.warnings
                .push(format!("Ignored a duplicate entry for '{dir}'."));
            continue;
        }
        entries.push((dir.clone(), info));
    }

    // Prefer Chrome's own order when it lists directories; otherwise natural order.
    let order: Vec<&str> = root
        .pointer("/profile/profiles_order")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    entries.sort_by_key(|(dir, _)| {
        let pos = order.iter().position(|o| o == dir).unwrap_or(usize::MAX);
        (pos, natural_key(dir))
    });

    for (dir, info) in entries {
        let display_name = clean_text(info.get("name")).unwrap_or_else(|| dir.clone());
        scan.profiles.push(ChromeProfile {
            exists_on_disk: on_disk(&dir),
            is_last_used: last_used == Some(dir.as_str()),
            user_name: clean_text(info.get("user_name")),
            avatar_index: avatar_index(info.get("avatar_icon")),
            display_name,
            directory: dir,
            duplicate_display_name: false,
        });
    }

    let names: Vec<String> = scan
        .profiles
        .iter()
        .map(|p| p.display_name.to_lowercase())
        .collect();
    for (i, p) in scan.profiles.iter_mut().enumerate() {
        p.duplicate_display_name = names
            .iter()
            .enumerate()
            .any(|(j, n)| j != i && *n == names[i]);
    }
    Ok(scan)
}

/// Reads `Local State` from disk through the environment and parses it.
pub fn scan_profiles(
    env: &dyn Environment,
    user_data: &UserDataDir,
) -> Result<ProfileScan, ChromeError> {
    let json = env
        .read_to_string(Path::new(&user_data.local_state))
        .map_err(|e| ChromeError::LocalStateUnreadable(e.kind().to_string()))?;
    let base = Path::new(&user_data.path);
    parse_local_state(&json, |dir| env.is_dir(&base.join(dir)))
}
