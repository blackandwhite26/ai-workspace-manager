use awm_core::{db, migrations};

#[test]
fn file_database_uses_wal_and_all_pragmas() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nested").join("awm.db");
    let mut conn = db::open(&path).unwrap();
    migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();

    let mode: String = conn
        .pragma_query_value(None, "journal_mode", |r| r.get(0))
        .unwrap();
    assert_eq!(mode.to_lowercase(), "wal");
    let fk: i64 = conn
        .pragma_query_value(None, "foreign_keys", |r| r.get(0))
        .unwrap();
    assert_eq!(fk, 1);
    let sync: i64 = conn
        .pragma_query_value(None, "synchronous", |r| r.get(0))
        .unwrap();
    assert_eq!(sync, 1, "NORMAL");
    let busy: i64 = conn
        .pragma_query_value(None, "busy_timeout", |r| r.get(0))
        .unwrap();
    assert_eq!(busy, db::BUSY_TIMEOUT_MS as i64);
    assert!(path.exists());
}

#[test]
fn reopening_applies_pragmas_again_and_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("awm.db");
    {
        let mut conn = db::open(&path).unwrap();
        migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
        conn.execute("INSERT INTO application_settings (key, value_json, updated_at) VALUES ('k','1','2026-11-07T10:00:00.000Z')", []).unwrap();
    }
    let mut conn = db::open(&path).unwrap();
    let fk: i64 = conn
        .pragma_query_value(None, "foreign_keys", |r| r.get(0))
        .unwrap();
    assert_eq!(
        fk, 1,
        "foreign keys are per-connection and must be re-enabled"
    );
    let report = migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
    assert!(report.applied.is_empty());
    let n: i64 = conn
        .query_row("SELECT COUNT(*) FROM application_settings", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(n, 1);
}
