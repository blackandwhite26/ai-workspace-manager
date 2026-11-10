use thiserror::Error;

pub type CoreResult<T> = Result<T, CoreError>;

/// One typed error for the core. Stable codes for the UI are added with the command layer (US-0104).
#[derive(Debug, Error)]
pub enum CoreError {
    #[error("database error: {0}")]
    Database(rusqlite::Error),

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

    #[error("{0}")]
    Conflict(String),

    #[error("not found: {0}")]
    NotFound(String),

    #[error("{0}")]
    Chrome(#[from] crate::chrome::ChromeError),
}

const SQLITE_CONSTRAINT_FOREIGNKEY: i32 = 787;
const SQLITE_CONSTRAINT_PRIMARYKEY: i32 = 1555;
const SQLITE_CONSTRAINT_TRIGGER: i32 = 1811;
const SQLITE_CONSTRAINT_UNIQUE: i32 = 2067;

/// Rules enforced by the database (triggers, unique indexes, foreign keys) become `Conflict`
/// with a readable message instead of leaking raw SQL errors to the UI.
impl From<rusqlite::Error> for CoreError {
    fn from(e: rusqlite::Error) -> Self {
        if let rusqlite::Error::SqliteFailure(err, message) = &e {
            match err.extended_code {
                SQLITE_CONSTRAINT_TRIGGER => {
                    let text = message
                        .clone()
                        .unwrap_or_else(|| "a rule of the database prevented this change".into());
                    return CoreError::Conflict(sentence(&text));
                }
                SQLITE_CONSTRAINT_UNIQUE | SQLITE_CONSTRAINT_PRIMARYKEY => {
                    return CoreError::Conflict(
                        "an item with the same unique value already exists".into(),
                    )
                }
                SQLITE_CONSTRAINT_FOREIGNKEY => {
                    return CoreError::Conflict("related records prevent this change".into())
                }
                _ => {}
            }
        }
        CoreError::Database(e)
    }
}

/// Rules written as lowercase fragments in triggers become sentences for people.
fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => {
            let rest: String = chars.collect();
            let end = if rest.ends_with('.') { "" } else { "." };
            format!("{}{rest}{end}", first.to_uppercase())
        }
        None => String::new(),
    }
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
    fn conflicts_display_as_plain_sentences() {
        assert_eq!(
            CoreError::Conflict("Stop the session.".into()).to_string(),
            "Stop the session."
        );
        assert_eq!(
            sentence("stop the running session before switching project"),
            "Stop the running session before switching project."
        );
        assert_eq!(sentence("Already a sentence."), "Already a sentence.");
        assert_eq!(sentence(""), "");
    }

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
