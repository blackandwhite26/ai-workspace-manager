use super::discovery::{ChromeExecutable, UserDataDir};
use super::env::Environment;
use super::local_state::is_profile_directory;
use super::ChromeError;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Starts a program without waiting for it. Never goes through a shell.
pub trait ProcessRunner: Send + Sync {
    fn spawn(&self, program: &Path, args: &[OsString]) -> io::Result<()>;
}

pub struct SystemRunner;

impl ProcessRunner for SystemRunner {
    fn spawn(&self, program: &Path, args: &[OsString]) -> io::Result<()> {
        use std::process::{Command, Stdio};
        // The child keeps running after the handle is dropped.
        Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map(|_| ())
    }
}

/// Records spawn requests instead of running them. For tests.
#[derive(Default)]
pub struct RecordingRunner {
    pub calls: Mutex<Vec<(PathBuf, Vec<OsString>)>>,
    pub fail_with: Option<io::ErrorKind>,
}

impl ProcessRunner for RecordingRunner {
    fn spawn(&self, program: &Path, args: &[OsString]) -> io::Result<()> {
        if let Some(kind) = self.fail_with {
            return Err(io::Error::from(kind));
        }
        self.calls
            .lock()
            .unwrap()
            .push((program.to_path_buf(), args.to_vec()));
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchPlan {
    pub program: PathBuf,
    pub args: Vec<OsString>,
}

/// Builds the exact process invocation. The profile must already exist on disk: launching a
/// missing profile would make Chrome create a new one, which this app never does.
pub fn plan_launch(
    env: &dyn Environment,
    exe: &ChromeExecutable,
    user_data: &UserDataDir,
    profile_directory: &str,
) -> Result<LaunchPlan, ChromeError> {
    if !is_profile_directory(profile_directory) {
        return Err(ChromeError::InvalidProfileName);
    }
    if !env.is_dir(&Path::new(&user_data.path).join(profile_directory)) {
        return Err(ChromeError::ProfileMissing(profile_directory.to_owned()));
    }
    let mut args = vec![OsString::from(format!(
        "--profile-directory={profile_directory}"
    ))];
    // Only pass the user data directory when the user chose a non-default one, so Chrome
    // keeps using exactly the directory (and logins) it already has.
    if user_data.is_custom {
        args.push(OsString::from(format!(
            "--user-data-dir={}",
            user_data.path
        )));
    }
    Ok(LaunchPlan {
        program: PathBuf::from(&exe.path),
        args,
    })
}

pub fn launch(runner: &dyn ProcessRunner, plan: &LaunchPlan) -> Result<(), ChromeError> {
    runner.spawn(&plan.program, &plan.args).map_err(|e| {
        ChromeError::LaunchFailed(match e.kind() {
            io::ErrorKind::NotFound => "the Chrome executable was not found".to_owned(),
            io::ErrorKind::PermissionDenied => "permission denied".to_owned(),
            other => other.to_string(),
        })
    })
}
