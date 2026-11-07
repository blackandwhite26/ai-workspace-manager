use crate::error::{CoreError, CoreResult};
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy)]
pub struct Migration {
    pub version: u32,
    pub name: &'static str,
    pub sql: &'static str,
}

/// Ordered, append-only. Never edit an applied migration: the checksum is verified.
pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "core",
        sql: include_str!("../migrations/0001_core.sql"),
    },
    Migration {
        version: 2,
        name: "sessions",
        sql: include_str!("../migrations/0002_sessions.sql"),
    },
    Migration {
        version: 3,
        name: "quota_extension",
        sql: include_str!("../migrations/0003_quota_extension.sql"),
    },
    Migration {
        version: 4,
        name: "support",
        sql: include_str!("../migrations/0004_support.sql"),
    },
    Migration {
        version: 5,
        name: "updated_at_triggers",
        sql: include_str!("../migrations/0005_updated_at_triggers.sql"),
    },
    Migration {
        version: 6,
        name: "seed_providers",
        sql: include_str!("../migrations/0006_seed_providers.sql"),
    },
];

pub fn latest_version() -> u32 {
    MIGRATIONS.last().map_or(0, |m| m.version)
}

#[derive(Debug, PartialEq, Eq)]
pub struct MigrationReport {
    pub from_version: u32,
    pub to_version: u32,
    pub applied: Vec<u32>,
}

fn checksum(sql: &str) -> String {
    format!("{:x}", Sha256::digest(sql.as_bytes()))
}

fn ensure_history_table(conn: &Connection) -> CoreResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
           version INTEGER PRIMARY KEY,
           name TEXT NOT NULL,
           checksum TEXT NOT NULL,
           applied_at TEXT NOT NULL
         ) STRICT;",
    )?;
    Ok(())
}

/// Highest applied version, or 0 for a database with no history.
pub fn current_version(conn: &Connection) -> CoreResult<u32> {
    ensure_history_table(conn)?;
    let v: Option<u32> = conn.query_row("SELECT MAX(version) FROM schema_migrations", [], |r| {
        r.get(0)
    })?;
    Ok(v.unwrap_or(0))
}

/// Applies every pending migration of the built-in list.
/// `before_upgrade` runs only when an existing database (version > 0) has pending migrations,
/// so callers can take a `pre_migration` backup (US-0901). If it fails, nothing is migrated.
pub fn migrate(
    conn: &mut Connection,
    before_upgrade: impl FnOnce(u32, u32) -> CoreResult<()>,
) -> CoreResult<MigrationReport> {
    migrate_with(conn, MIGRATIONS, before_upgrade)
}

/// Same as [`migrate`] with an explicit list (used by tests for failure injection).
pub fn migrate_with(
    conn: &mut Connection,
    migrations: &[Migration],
    before_upgrade: impl FnOnce(u32, u32) -> CoreResult<()>,
) -> CoreResult<MigrationReport> {
    ensure_history_table(conn)?;

    let applied: Vec<(u32, String)> = {
        let mut stmt =
            conn.prepare("SELECT version, checksum FROM schema_migrations ORDER BY version")?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
        rows.collect::<Result<_, _>>()?
    };

    let known_latest = migrations.last().map_or(0, |m| m.version);
    let from_version = applied.last().map_or(0, |(v, _)| *v);
    if from_version > known_latest {
        return Err(CoreError::SchemaTooNew {
            found: from_version,
            supported: known_latest,
        });
    }

    for (version, stored) in &applied {
        let Some(m) = migrations.iter().find(|m| m.version == *version) else {
            return Err(CoreError::MigrationHistory(format!(
                "applied migration {version} is unknown to this build"
            )));
        };
        if checksum(m.sql) != *stored {
            return Err(CoreError::MigrationHistory(format!(
                "migration {version} ({}) was modified after being applied",
                m.name
            )));
        }
    }

    let pending: Vec<&Migration> = migrations
        .iter()
        .filter(|m| m.version > from_version)
        .collect();
    if pending.is_empty() {
        return Ok(MigrationReport {
            from_version,
            to_version: from_version,
            applied: vec![],
        });
    }

    if from_version > 0 {
        before_upgrade(from_version, known_latest)
            .map_err(|e| CoreError::PreMigrationBackup(e.to_string()))?;
    }

    let mut done = Vec::new();
    for m in pending {
        let tx = conn.transaction()?;
        let result = (|| -> rusqlite::Result<()> {
            tx.execute_batch(m.sql)?;
            tx.execute(
                "INSERT INTO schema_migrations (version, name, checksum, applied_at)
                 VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%fZ','now'))",
                params![m.version, m.name, checksum(m.sql)],
            )?;
            tx.pragma_update(None, "user_version", m.version)?;
            Ok(())
        })();
        match result {
            Ok(()) => {
                tx.commit()?;
                done.push(m.version);
            }
            Err(source) => {
                // Dropping the transaction rolls it back.
                return Err(CoreError::Migration {
                    version: m.version,
                    name: m.name,
                    source,
                });
            }
        }
    }
    Ok(MigrationReport {
        from_version,
        to_version: known_latest,
        applied: done,
    })
}
