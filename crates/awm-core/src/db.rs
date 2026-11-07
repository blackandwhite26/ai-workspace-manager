use crate::error::{CoreError, CoreResult};
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

pub const BUSY_TIMEOUT_MS: u64 = 5000;

/// Per-connection settings. These are NOT persisted by SQLite, so every connection must call this.
pub fn configure(conn: &Connection) -> CoreResult<()> {
    conn.pragma_update(None, "foreign_keys", "ON")?;
    conn.busy_timeout(Duration::from_millis(BUSY_TIMEOUT_MS))?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    Ok(())
}

/// Opens (creating if needed) the application database in WAL mode with all pragmas applied.
pub fn open(path: &Path) -> CoreResult<Connection> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let conn = Connection::open(path)?;
    let mode: String =
        conn.pragma_update_and_check(None, "journal_mode", "WAL", |row| row.get(0))?;
    if !mode.eq_ignore_ascii_case("wal") {
        return Err(CoreError::Database(rusqlite::Error::ExecuteReturnedResults));
    }
    configure(&conn)?;
    Ok(conn)
}

/// In-memory database for tests. WAL does not apply to memory databases.
pub fn open_in_memory() -> CoreResult<Connection> {
    let conn = Connection::open_in_memory()?;
    configure(&conn)?;
    Ok(conn)
}
