use std::collections::{HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};

/// The machine as the Chrome code sees it: environment variables and the file system.
pub trait Environment: Send + Sync {
    fn var(&self, name: &str) -> Option<String>;
    fn is_file(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    fn read_to_string(&self, path: &Path) -> io::Result<String>;
}

pub struct SystemEnvironment;

impl Environment for SystemEnvironment {
    fn var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok().filter(|v| !v.is_empty())
    }
    fn is_file(&self, path: &Path) -> bool {
        path.is_file()
    }
    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }
}

/// In-memory machine for tests and fixtures.
#[derive(Default, Clone)]
pub struct MemoryEnvironment {
    vars: HashMap<String, String>,
    files: HashMap<PathBuf, Result<String, io::ErrorKind>>,
    dirs: HashSet<PathBuf>,
}

impl MemoryEnvironment {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn with_var(mut self, name: &str, value: &str) -> Self {
        self.vars.insert(name.to_owned(), value.to_owned());
        self
    }
    pub fn with_file(mut self, path: impl Into<PathBuf>, content: &str) -> Self {
        self.files.insert(path.into(), Ok(content.to_owned()));
        self
    }
    /// A file that exists but cannot be read (for example permission denied).
    pub fn with_unreadable_file(mut self, path: impl Into<PathBuf>) -> Self {
        self.files
            .insert(path.into(), Err(io::ErrorKind::PermissionDenied));
        self
    }
    pub fn with_dir(mut self, path: impl Into<PathBuf>) -> Self {
        self.dirs.insert(path.into());
        self
    }
}

impl Environment for MemoryEnvironment {
    fn var(&self, name: &str) -> Option<String> {
        self.vars.get(name).cloned()
    }
    fn is_file(&self, path: &Path) -> bool {
        self.files.contains_key(path)
    }
    fn is_dir(&self, path: &Path) -> bool {
        self.dirs.contains(path)
    }
    fn read_to_string(&self, path: &Path) -> io::Result<String> {
        match self.files.get(path) {
            Some(Ok(s)) => Ok(s.clone()),
            Some(Err(kind)) => Err(io::Error::from(*kind)),
            None => Err(io::Error::from(io::ErrorKind::NotFound)),
        }
    }
}
