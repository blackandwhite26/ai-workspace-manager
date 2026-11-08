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

    #[error("invalid input: {0}")]
    Validation(#[from] crate::validation::ValidationError),

    #[error("conflict: {0}")]
    Conflict(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("{0}")]
    Chrome(#[from] crate::chrome::ChromeError),
}

impl CoreError {
    /// Stable machine-readable code for the UI. Messages may change; codes must not.
    pub fn code(&self) -> &'static str {
        match self {
            CoreError::Database(_) => "database",
            CoreError::Io(_) => "io",
            CoreError::Migration { .. } => "migration_failed",
            CoreError::SchemaTooNew { .. } => "schema_too_new",
            CoreError::MigrationHistory(_) => "migration_history",
            CoreError::PreMigrationBackup(_) => "pre_migration_backup",
            CoreError::Validation(_) => "validation",
            CoreError::Conflict(_) => "conflict",
            CoreError::NotFound(_) => "not_found",
            CoreError::Chrome(e) => e.code(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_variant_has_a_distinct_stable_code() {
        let errors = [
            CoreError::Database(rusqlite::Error::QueryReturnedNoRows),
            CoreError::Io(std::io::Error::other("x")),
            CoreError::Migration {
                version: 1,
                name: "n",
                source: rusqlite::Error::QueryReturnedNoRows,
            },
            CoreError::SchemaTooNew {
                found: 2,
                supported: 1,
            },
            CoreError::MigrationHistory("x".into()),
            CoreError::PreMigrationBackup("x".into()),
            CoreError::Validation(crate::validation::ValidationError {
                field: "f",
                reason: "r",
            }),
            CoreError::Conflict("x".into()),
            CoreError::NotFound("x".into()),
            CoreError::Chrome(crate::chrome::ChromeError::LocalStateMalformed),
        ];
        let mut codes: Vec<_> = errors.iter().map(CoreError::code).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), errors.len());
        assert_eq!(
            CoreError::SchemaTooNew {
                found: 2,
                supported: 1
            }
            .code(),
            "schema_too_new"
        );
    }
}
