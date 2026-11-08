//! Chrome discovery, profile parsing and launching. Everything touching the machine goes through
//! [`env::Environment`] and [`launch::ProcessRunner`], so it is tested with fixtures and fakes.
//! Chrome's files and profile metadata are untrusted input (docs/SECURITY.md).
pub mod discovery;
pub mod env;
pub mod launch;
pub mod local_state;

use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ChromeError {
    #[error("Google Chrome was not found. Searched: {searched}")]
    NotInstalled { searched: String },
    #[error("the chosen Chrome executable is not valid: {0}")]
    CustomExecutableInvalid(String),
    #[error("Chrome's user data directory was not found")]
    UserDataDirNotFound,
    #[error("the Chrome user data directory does not exist: {0}")]
    UserDataDirMissing(String),
    #[error("Chrome's Local State file was not found in {0}")]
    LocalStateMissing(String),
    #[error("Chrome's Local State file could not be read: {0}")]
    LocalStateUnreadable(String),
    #[error("Chrome's Local State file is not valid JSON")]
    LocalStateMalformed,
    #[error("invalid Chrome profile name")]
    InvalidProfileName,
    #[error("Chrome profile '{0}' does not exist on disk")]
    ProfileMissing(String),
    #[error("could not start Chrome: {0}")]
    LaunchFailed(String),
}

impl ChromeError {
    pub fn code(&self) -> &'static str {
        match self {
            ChromeError::NotInstalled { .. } => "chrome_not_installed",
            ChromeError::CustomExecutableInvalid(_) => "chrome_executable_invalid",
            ChromeError::UserDataDirNotFound => "chrome_user_data_not_found",
            ChromeError::UserDataDirMissing(_) => "chrome_user_data_missing",
            ChromeError::LocalStateMissing(_) => "chrome_local_state_missing",
            ChromeError::LocalStateUnreadable(_) => "chrome_local_state_unreadable",
            ChromeError::LocalStateMalformed => "chrome_local_state_malformed",
            ChromeError::InvalidProfileName => "chrome_invalid_profile_name",
            ChromeError::ProfileMissing(_) => "chrome_profile_missing",
            ChromeError::LaunchFailed(_) => "chrome_launch_failed",
        }
    }
}
