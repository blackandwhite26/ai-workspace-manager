use thiserror::Error;

pub type CoreResult<T> = Result<T, CoreError>;

/// One typed error for the core. Stable codes for the UI are added with the command layer (US-0104).
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("migration {version} ({name}) failed and was rolled back: {source}")]
    Migration {
        version: u32,
        name: &'static str,
        source: rusqlite::Error,
    },

    #[error("database schema version {found} is newer than this app supports ({supported}); update the app")]
    SchemaTooNew { found: u32, supported: u32 },

    #[error("migration history is inconsistent: {0}")]
    MigrationHistory(String),

    #[error("pre-migration backup failed: {0}")]
    PreMigrationBackup(String),
}
