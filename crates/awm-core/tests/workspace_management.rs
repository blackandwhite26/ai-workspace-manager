use awm_core::clock::{format_utc_ms, FixedClock};
use awm_core::service::projects::{self, CreateProjectInput};
use awm_core::service::workspaces::{self, RegisterInput};
use awm_core::{CoreError, Store};
use rusqlite::params;

const T0: i64 = 1_793_952_000_000;
const CLOCK: FixedClock = FixedClock(T0);

fn store() -> (tempfile::TempDir, Store) {
    let dir = tempfile::tempdir().unwrap();
    let s = Store::open(dir.path()).unwrap();
    (dir, s)
}

fn register(store: &Store, dir: &str, name: &str) -> awm_core::repo::workspaces::Workspace {
    workspaces::register(
        store,
        &CLOCK,
        RegisterInput {
            name: name.into(),
            provider_id: "claude".into(),
            chrome_profile_directory: dir.into(),
            chrome_profile_name: None,
            account_label: None,
        },
    )
    .unwrap()
}

fn project(store: &Store, ws: &str, name: &str) -> String {
    projects::create(
        store,
        &CLOCK,
        CreateProjectInput {
            workspace_id: ws.into(),
            name: name.into(),
            description: None,
            priority: None,
            current_phase: None,
            started_on: None,
            target_on: None,
        },
    )
    .unwrap()
    .id
}

fn events(store: &Store, ws: &str) -> Vec<String> {
    store
        .with_conn(|c| {
            let mut stmt = c.prepare("SELECT event_type FROM activity_events WHERE workspace_id = ?1 AND entity_type = 'workspace' ORDER BY occurred_at, id")?;
            let rows = stmt.query_map([ws], |r| r.get::<_, String>(0))?;
            Ok(rows.collect::<Result<Vec<_>, _>>()?)
        })
        .unwrap()
}

#[test]
fn detail_reports_projects_active_project_and_session_state() {
    let (_d, s) = store();
    let ws = register(&s, "Default", "Claude");
    let d = workspaces::detail(&s, &ws.id).unwrap();
    assert_eq!(
        (
            d.project_count,
            d.active_project_id.clone(),
            d.has_running_session
        ),
        (0, None, false)
    );

    let p = project(&s, &ws.id, "Alpha");
    project(&s, &ws.id, "Beta");
    s.with_conn(|c| Ok(c.execute("INSERT INTO work_sessions (id, workspace_id, project_id, started_at, last_heartbeat_at, created_at) VALUES ('s', ?1, ?2, ?3, ?3, ?3)", params![ws.id, p, format_utc_ms(T0)])?)).unwrap();
    let d = workspaces::detail(&s, &ws.id).unwrap();
    assert_eq!(
        (d.project_count, d.active_project_id, d.has_running_session),
        (2, Some(p), true)
    );
    assert_eq!(
        workspaces::detail(&s, "nope").unwrap_err().code(),
        "not_found"
    );
}

#[test]
fn a_workspace_can_be_disabled_and_enabled() {
    let (_d, s) = store();
    let ws = register(&s, "Default", "Claude");
    assert!(ws.is_enabled);
    assert!(
        !workspaces::set_enabled(&s, &FixedClock(T0 + 1000), &ws.id, false)
            .unwrap()
            .is_enabled
    );
    assert!(
        workspaces::set_enabled(&s, &FixedClock(T0 + 2000), &ws.id, true)
            .unwrap()
            .is_enabled
    );
    assert_eq!(
        events(&s, &ws.id),
        [
            "workspace_registered",
            "workspace_disabled",
            "workspace_enabled"
        ]
    );
    assert_eq!(
        workspaces::set_enabled(&s, &CLOCK, "nope", true)
            .unwrap_err()
            .code(),
        "not_found"
    );
}

#[test]
fn archiving_keeps_the_data_frees_the_profile_and_is_refused_during_a_session() {
    let (_d, s) = store();
    let ws = register(&s, "Default", "Claude");
    let p = project(&s, &ws.id, "Alpha");
    s.with_conn(|c| Ok(c.execute("INSERT INTO work_sessions (id, workspace_id, project_id, started_at, last_heartbeat_at, created_at) VALUES ('s', ?1, ?2, ?3, ?3, ?3)", params![ws.id, p, format_utc_ms(T0)])?)).unwrap();

    let err = workspaces::archive(&s, &CLOCK, &ws.id).unwrap_err();
    assert!(matches!(&err, CoreError::Conflict(m) if m.contains("Stop the running session")));
    assert_eq!(workspaces::list(&s).unwrap().len(), 1, "nothing changed");

    s.with_conn(|c| Ok(c.execute("UPDATE work_sessions SET status='completed', ended_at=?1, end_reason='user' WHERE id='s'", [format_utc_ms(T0 + 1000)])?)).unwrap();
    workspaces::archive(&s, &CLOCK, &ws.id).unwrap();
    assert!(workspaces::list(&s).unwrap().is_empty());
    assert_eq!(
        workspaces::detail(&s, &ws.id).unwrap_err().code(),
        "not_found"
    );

    // The history is still in the database, and the Chrome profile can be registered again.
    let kept: i64 = s
        .with_conn(|c| {
            Ok(c.query_row(
                "SELECT COUNT(*) FROM projects WHERE workspace_id = ?1",
                [&ws.id],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(kept, 1);
    register(&s, "Default", "Claude again");
    assert_eq!(
        workspaces::archive(&s, &CLOCK, &ws.id).unwrap_err().code(),
        "not_found",
        "already archived"
    );
}

#[test]
fn database_rules_surface_as_readable_conflicts_not_raw_sql() {
    let (_d, s) = store();
    let ws = register(&s, "Default", "Claude");
    let res = s.with_conn(|c| {
        // A second workspace row with the same id: primary key violation
        c.execute("INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at) VALUES (?1,'x','claude','Profile 9',?2,?2)", params![ws.id, format_utc_ms(T0)])?;
        Ok(())
    });
    assert!(
        matches!(&res, Err(CoreError::Conflict(m)) if !m.to_lowercase().contains("sqlite")),
        "{res:?}"
    );

    let res = s.with_conn(|c| {
        c.execute("INSERT INTO projects (id, workspace_id, name, created_at, updated_at) VALUES ('p','missing','P',?1,?1)", [format_utc_ms(T0)])?;
        Ok(())
    });
    assert!(
        matches!(&res, Err(CoreError::Conflict(_))),
        "foreign key violation: {res:?}"
    );

    let res = s.with_conn(|c| {
        c.execute("INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at) VALUES ('w','x','claude','not a profile',?1,?1)", [format_utc_ms(T0)])?;
        Ok(())
    });
    assert!(
        matches!(&res, Err(CoreError::Database(_))),
        "other failures stay database errors: {res:?}"
    );
}
