use awm_core::{migrations, Store};

#[test]
fn opens_creates_the_directory_and_migrates() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("AI Workspace Manager");
    let store = Store::open(&data_dir).unwrap();
    let info = store.info().unwrap();
    assert_eq!(info.schema_version, migrations::latest_version());
    assert_eq!(info.database_path, data_dir.join("awm.db"));
    assert!(info.database_path.exists());
}

#[test]
fn reopening_keeps_data() {
    let dir = tempfile::tempdir().unwrap();
    {
        let store = Store::open(dir.path()).unwrap();
        store
            .with_conn(|c| {
                c.execute(
                    "INSERT INTO application_settings (key, value_json, updated_at) VALUES ('k','1','2026-11-07T10:00:00.000Z')",
                    [],
                )?;
                Ok(())
            })
            .unwrap();
    }
    let store = Store::open(dir.path()).unwrap();
    let n: i64 = store
        .with_conn(|c| {
            Ok(
                c.query_row("SELECT COUNT(*) FROM application_settings", [], |r| {
                    r.get(0)
                })?,
            )
        })
        .unwrap();
    assert_eq!(n, 1);
}

#[test]
fn the_store_stays_usable_after_a_panic_in_another_holder() {
    let dir = tempfile::tempdir().unwrap();
    let store = std::sync::Arc::new(Store::open(dir.path()).unwrap());
    let s = store.clone();
    let _ = std::thread::spawn(move || {
        let _ = s.with_conn(|_| -> awm_core::CoreResult<()> { panic!("boom") });
    })
    .join();
    assert_eq!(
        store.info().unwrap().schema_version,
        migrations::latest_version()
    );
}
