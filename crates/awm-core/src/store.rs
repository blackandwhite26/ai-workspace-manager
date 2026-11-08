use crate::db;
use crate::error::CoreResult;
use crate::migrations;
use rusqlite::Connection;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

pub const DATABASE_FILE: &str = "awm.db";

/// The desktop process is the only database writer, so it owns exactly one connection behind a mutex.
pub struct Store {
    conn: Mutex<Connection>,
    path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreInfo {
    pub schema_version: u32,
    pub database_path: PathBuf,
}

impl Store {
    /// Opens `<data_dir>/awm.db`, creating the directory and database if needed, and applies migrations.
    /// A `pre_migration` backup is added in US-0901; until then the upgrade hook does nothing.
    pub fn open(data_dir: &Path) -> CoreResult<Self> {
        let path = data_dir.join(DATABASE_FILE);
        let mut conn = db::open(&path)?;
        migrations::migrate(&mut conn, |_from, _to| Ok(()))?;
        Ok(Self {
            conn: Mutex::new(conn),
            path,
        })
    }

    /// Runs `f` with exclusive access to the connection. A panic in another holder does not
    /// poison the store: SQLite state is transactional, so the connection is still usable.
    pub fn with_conn<T>(&self, f: impl FnOnce(&mut Connection) -> CoreResult<T>) -> CoreResult<T> {
        let mut guard: MutexGuard<'_, Connection> = self
            .conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f(&mut guard)
    }

    pub fn info(&self) -> CoreResult<StoreInfo> {
        let schema_version = self.with_conn(|c| migrations::current_version(c))?;
        Ok(StoreInfo {
            schema_version,
            database_path: self.path.clone(),
        })
    }
}
