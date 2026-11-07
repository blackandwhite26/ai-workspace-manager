mod common;
use awm_core::db;
use awm_core::error::CoreError;
use awm_core::migrations::{self, Migration, MIGRATIONS};
use common::*;
use rusqlite::params;
use std::cell::Cell;

fn table_exists(c: &rusqlite::Connection, name: &str) -> bool {
    c.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
        [name],
        |r| r.get::<_, i64>(0),
    )
    .unwrap()
        == 1
}

#[test]
fn applies_everything_to_an_empty_database() {
    let mut conn = db::open_in_memory().unwrap();
    let report = migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
    assert_eq!(report.from_version, 0);
    assert_eq!(report.to_version, migrations::latest_version());
    assert_eq!(report.applied.len(), MIGRATIONS.len());
    assert_eq!(
        migrations::current_version(&conn).unwrap(),
        migrations::latest_version()
    );
    let uv: u32 = conn
        .pragma_query_value(None, "user_version", |r| r.get(0))
        .unwrap();
    assert_eq!(uv, migrations::latest_version());
    for t in [
        "ai_workspaces",
        "projects",
        "sprints",
        "tasks",
        "work_sessions",
        "quota_events",
        "git_repositories",
        "application_settings",
        "backup_history",
        "extension_registrations",
    ] {
        assert!(table_exists(&conn, t), "missing table {t}");
    }
    let providers: i64 = conn
        .query_row("SELECT COUNT(*) FROM providers", [], |r| r.get(0))
        .unwrap();
    assert_eq!(providers, 7);
}

#[test]
fn is_idempotent() {
    let mut conn = fresh();
    let report = migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
    assert!(report.applied.is_empty());
    assert_eq!(report.from_version, report.to_version);
}

#[test]
fn a_failed_upgrade_keeps_existing_data_and_earlier_migrations() {
    let mut conn = db::open_in_memory().unwrap();
    migrations::migrate_with(&mut conn, &MIGRATIONS[..3], |_, _| Ok(())).unwrap();
    // Version 3 has no seeded providers yet; add one so a workspace can reference it.
    conn.execute(
        "INSERT INTO providers (id, name, is_builtin) VALUES ('claude','Claude',1)",
        [],
    )
    .unwrap();
    workspace(&conn, "w1", "Default");
    project(&conn, "p1", "w1");
    activate(&conn, "w1", "p1").unwrap();
    task(&conn, "t1", "p1", None).unwrap();

    let calls = Cell::new(0);
    let report = migrations::migrate_with(&mut conn, MIGRATIONS, |from, to| {
        calls.set(calls.get() + 1);
        assert_eq!((from, to), (3, migrations::latest_version()));
        Ok(())
    });
    // The seed migration inserts 'claude' again; the upgrade must fail cleanly rather than corrupt data.
    assert!(report.is_err());
    assert_eq!(calls.get(), 1);
    let tasks: i64 = conn
        .query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))
        .unwrap();
    assert_eq!(tasks, 1, "existing data must survive a failed upgrade");
    assert_eq!(
        migrations::current_version(&conn).unwrap(),
        5,
        "migrations before the failing one stay applied"
    );
}

#[test]
fn upgrade_keeps_data_when_migrations_succeed() {
    let mut conn = db::open_in_memory().unwrap();
    migrations::migrate_with(&mut conn, &MIGRATIONS[..5], |_, _| Ok(())).unwrap();
    // Version 5 has no providers; add a non-conflicting custom one.
    conn.execute(
        "INSERT INTO providers (id, name, is_builtin) VALUES ('mine','Mine',0)",
        [],
    )
    .unwrap();
    conn.execute(
        "INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
         VALUES ('w1','W','mine','Default',?1,?1)", params![TS]).unwrap();
    migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
    let name: String = conn
        .query_row("SELECT name FROM ai_workspaces WHERE id='w1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(name, "W");
    assert_eq!(
        migrations::current_version(&conn).unwrap(),
        migrations::latest_version()
    );
}

#[test]
fn a_failing_migration_rolls_back_completely() {
    let mut conn = fresh();
    let latest = migrations::latest_version();
    let bad = Migration {
        version: latest + 1,
        name: "bad",
        sql:
            "CREATE TABLE half_done (id INTEGER); INSERT INTO table_that_does_not_exist VALUES (1);",
    };
    let mut list = MIGRATIONS.to_vec();
    list.push(bad);

    let err = migrations::migrate_with(&mut conn, &list, |_, _| Ok(())).unwrap_err();
    assert!(
        matches!(err, CoreError::Migration { version, name: "bad", .. } if version == latest + 1)
    );
    assert!(
        !table_exists(&conn, "half_done"),
        "partial DDL must be rolled back"
    );
    assert_eq!(migrations::current_version(&conn).unwrap(), latest);
}

#[test]
fn detects_a_migration_edited_after_it_was_applied() {
    let mut conn = fresh();
    let mut list = MIGRATIONS.to_vec();
    list[0] = Migration {
        sql: "CREATE TABLE tampered (id TEXT);",
        ..list[0]
    };
    let err = migrations::migrate_with(&mut conn, &list, |_, _| Ok(())).unwrap_err();
    assert!(matches!(err, CoreError::MigrationHistory(m) if m.contains("modified")));
}

#[test]
fn refuses_a_database_from_a_newer_app() {
    let mut conn = fresh();
    conn.execute(
        "INSERT INTO schema_migrations (version, name, checksum, applied_at) VALUES (999, 'future', 'x', ?1)",
        [TS],
    ).unwrap();
    let err = migrations::migrate(&mut conn, |_, _| Ok(())).unwrap_err();
    assert!(matches!(err, CoreError::SchemaTooNew { found: 999, .. }));
}

#[test]
fn pre_upgrade_hook_is_skipped_for_fresh_databases_and_can_veto_upgrades() {
    let mut conn = db::open_in_memory().unwrap();
    let called = Cell::new(false);
    migrations::migrate(&mut conn, |_, _| {
        called.set(true);
        Ok(())
    })
    .unwrap();
    assert!(
        !called.get(),
        "no backup is needed for a brand-new database"
    );

    let mut conn = db::open_in_memory().unwrap();
    migrations::migrate_with(&mut conn, &MIGRATIONS[..2], |_, _| Ok(())).unwrap();
    let err = migrations::migrate(&mut conn, |_, _| {
        Err(CoreError::Io(std::io::Error::other("disk full")))
    })
    .unwrap_err();
    assert!(matches!(err, CoreError::PreMigrationBackup(m) if m.contains("disk full")));
    assert_eq!(
        migrations::current_version(&conn).unwrap(),
        2,
        "a failed backup must stop the upgrade"
    );
}
