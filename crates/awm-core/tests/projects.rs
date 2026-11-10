use awm_core::clock::{format_utc_ms, FixedClock};
use awm_core::repo::projects::{Project, ProjectFilter};
use awm_core::repo::workspaces::Workspace;
use awm_core::service::projects::{self, CreateProjectInput, UpdateProjectInput};
use awm_core::service::workspaces::{self, RegisterInput};
use awm_core::{CoreError, Store};
use rusqlite::params;

const T0: i64 = 1_793_952_000_000; // 2026-11-06T08:00:00Z
const CLOCK: FixedClock = FixedClock(T0);

fn setup() -> (tempfile::TempDir, Store, Workspace) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let ws = register(&store, "Default", "Claude (work)", "claude");
    (dir, store, ws)
}

fn register(store: &Store, dir: &str, name: &str, provider: &str) -> Workspace {
    workspaces::register(
        store,
        &CLOCK,
        RegisterInput {
            name: name.into(),
            provider_id: provider.into(),
            chrome_profile_directory: dir.into(),
            chrome_profile_name: None,
            account_label: None,
        },
    )
    .unwrap()
}

fn input(ws: &str, name: &str) -> CreateProjectInput {
    CreateProjectInput {
        workspace_id: ws.into(),
        name: name.into(),
        description: None,
        priority: None,
        current_phase: None,
        started_on: None,
        target_on: None,
    }
}

fn create(store: &Store, ws: &str, name: &str) -> Project {
    projects::create(store, &CLOCK, input(ws, name)).unwrap()
}

fn update_input(name: &str) -> UpdateProjectInput {
    UpdateProjectInput {
        name: name.into(),
        description: None,
        priority: "medium".into(),
        current_phase: None,
        started_on: None,
        target_on: None,
    }
}

fn sql(store: &Store, query: &str, args: impl rusqlite::Params) {
    store.with_conn(|c| Ok(c.execute(query, args)?)).unwrap();
}

fn scalar(store: &Store, query: &str) -> i64 {
    store
        .with_conn(|c| Ok(c.query_row(query, [], |r| r.get(0))?))
        .unwrap()
}

fn start_session(store: &Store, ws: &str, project: &str) {
    sql(
        store,
        "INSERT INTO work_sessions (id, workspace_id, project_id, started_at, last_heartbeat_at, created_at) VALUES (?1, ?2, ?3, ?4, ?4, ?4)",
        params![format!("s-{ws}"), ws, project, format_utc_ms(T0)],
    );
}

fn stop_session(store: &Store, ws: &str) {
    sql(
        store,
        "UPDATE work_sessions SET status='completed', ended_at=?2, end_reason='user' WHERE id=?1",
        params![format!("s-{ws}"), format_utc_ms(T0 + 3_600_000)],
    );
}

fn active(store: &Store, ws: &str) -> Option<String> {
    store
        .with_conn(|c| awm_core::repo::projects::get_active(c, ws))
        .unwrap()
}

fn error_of<T: std::fmt::Debug>(r: Result<T, CoreError>) -> CoreError {
    r.expect_err("expected an error")
}

// ---------- create ----------

#[test]
fn creates_a_project_with_defaults_and_makes_the_first_one_active() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "  SaaS Boilerplate  ");
    assert_eq!(p.name, "SaaS Boilerplate");
    assert_eq!(
        (
            p.status.as_str(),
            p.priority.as_str(),
            p.current_phase.as_deref()
        ),
        ("active", "medium", Some("planning"))
    );
    assert_eq!(p.created_at, "2026-11-06T08:00:00.000Z");
    assert_eq!(active(&store, &ws.id), Some(p.id.clone()));

    let second = create(&store, &ws.id, "Folya API");
    assert_eq!(
        active(&store, &ws.id),
        Some(p.id),
        "later projects do not steal the active slot"
    );
    assert_ne!(second.id, active(&store, &ws.id).unwrap());
}

#[test]
fn stores_every_field_and_trims_text() {
    let (_d, store, ws) = setup();
    let p = projects::create(
        &store,
        &CLOCK,
        CreateProjectInput {
            description: Some("  A tool\nwith two lines  ".into()),
            priority: Some("urgent".into()),
            current_phase: Some("code_review".into()),
            started_on: Some("2026-11-02".into()),
            target_on: Some("2027-01-15".into()),
            ..input(&ws.id, "P")
        },
    )
    .unwrap();
    assert_eq!(p.description.as_deref(), Some("A tool\nwith two lines"));
    assert_eq!(
        (p.priority.as_str(), p.current_phase.as_deref()),
        ("urgent", Some("code_review"))
    );
    assert_eq!(
        (p.started_on.as_deref(), p.target_on.as_deref()),
        (Some("2026-11-02"), Some("2027-01-15"))
    );
}

#[test]
fn rejects_invalid_input_without_writing_anything() {
    let (_d, store, ws) = setup();
    let cases = [
        CreateProjectInput {
            priority: Some("asap".into()),
            ..input(&ws.id, "P")
        },
        CreateProjectInput {
            current_phase: Some("coding".into()),
            ..input(&ws.id, "P")
        },
        CreateProjectInput {
            started_on: Some("2026-02-30".into()),
            ..input(&ws.id, "P")
        },
        CreateProjectInput {
            started_on: Some("2026-11-10".into()),
            target_on: Some("2026-11-09".into()),
            ..input(&ws.id, "P")
        },
        CreateProjectInput {
            description: Some("x".repeat(2001)),
            ..input(&ws.id, "P")
        },
        CreateProjectInput {
            description: Some("bell\u{7}".into()),
            ..input(&ws.id, "P")
        },
        input(&ws.id, "   "),
    ];
    for c in cases {
        assert_eq!(
            error_of(projects::create(&store, &CLOCK, c)).code(),
            "validation"
        );
    }
    assert_eq!(scalar(&store, "SELECT COUNT(*) FROM projects"), 0);
    assert_eq!(
        error_of(projects::create(&store, &CLOCK, input("missing", "P"))).code(),
        "not_found"
    );
}

#[test]
fn project_names_are_unique_per_workspace_ignoring_case_and_deleted_projects() {
    let (_d, store, ws) = setup();
    let other = register(&store, "Profile 1", "ChatGPT", "chatgpt");
    let a = create(&store, &ws.id, "Folya API");
    let err = error_of(projects::create(&store, &CLOCK, input(&ws.id, "folya api")));
    assert!(
        matches!(&err, CoreError::Conflict(m) if m.contains("folya api") && m.contains("Claude (work)"))
    );
    create(&store, &other.id, "Folya API");
    projects::delete(&store, &CLOCK, &a.id).unwrap();
    create(&store, &ws.id, "Folya API");
}

// ---------- update ----------

#[test]
fn updates_fields_and_checks_name_conflicts_against_other_projects_only() {
    let (_d, store, ws) = setup();
    let a = create(&store, &ws.id, "Alpha");
    create(&store, &ws.id, "Beta");
    let later = FixedClock(T0 + 60_000);

    let saved = projects::update(
        &store,
        &later,
        &a.id,
        UpdateProjectInput {
            description: Some("d".into()),
            priority: "high".into(),
            current_phase: Some("testing".into()),
            ..update_input("alpha")
        },
    )
    .unwrap();
    assert_eq!(
        saved.name, "alpha",
        "renaming to a different case of its own name is allowed"
    );
    assert_eq!(
        (saved.priority.as_str(), saved.current_phase.as_deref()),
        ("high", Some("testing"))
    );
    assert_eq!(saved.updated_at, "2026-11-06T08:01:00.000Z");

    assert_eq!(
        error_of(projects::update(
            &store,
            &later,
            &a.id,
            update_input("BETA")
        ))
        .code(),
        "conflict"
    );
    assert_eq!(
        error_of(projects::update(&store, &later, "nope", update_input("x"))).code(),
        "not_found"
    );
    assert_eq!(
        error_of(projects::update(
            &store,
            &later,
            &a.id,
            UpdateProjectInput {
                priority: "nope".into(),
                ..update_input("ok")
            }
        ))
        .code(),
        "validation"
    );
}

// ---------- list / search / filters ----------

#[test]
fn lists_with_filters_search_and_workspace_context() {
    let (_d, store, ws) = setup();
    let other = register(&store, "Profile 1", "ChatGPT (work)", "chatgpt");
    let alpha = create(&store, &ws.id, "Alpha API");
    let beta = projects::create(
        &store,
        &CLOCK,
        CreateProjectInput {
            description: Some("Billing service".into()),
            ..input(&ws.id, "Beta")
        },
    )
    .unwrap();
    let gamma = create(&store, &other.id, "Gamma");
    projects::set_status(&store, &CLOCK, &beta.id, "archived").unwrap();

    let all = projects::list(&store, &ProjectFilter::default()).unwrap();
    let names: Vec<_> = all.iter().map(|p| p.project.name.as_str()).collect();
    // Grouped by workspace (creation time, then name), then by project name. These two workspaces
    // were created at the same instant, so ChatGPT sorts before Claude.
    assert_eq!(
        names,
        ["Gamma", "Alpha API"],
        "archived projects are hidden by default"
    );
    assert!(
        all.iter().all(|p| p.is_active),
        "each workspace's first project is active"
    );
    let alpha_item = all.iter().find(|p| p.project.name == "Alpha API").unwrap();
    assert_eq!(
        (
            alpha_item.workspace_name.as_str(),
            alpha_item.provider_id.as_str()
        ),
        ("Claude (work)", "claude")
    );

    let archived = projects::list(
        &store,
        &ProjectFilter {
            status: Some("archived".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(archived.len(), 1);
    assert_eq!(archived[0].project.id, beta.id);

    let by_ws = projects::list(
        &store,
        &ProjectFilter {
            workspace_id: Some(other.id.clone()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        by_ws
            .iter()
            .map(|p| p.project.id.clone())
            .collect::<Vec<_>>(),
        std::slice::from_ref(&gamma.id)
    );

    for (needle, expected) in [
        ("alpha", 1),
        ("API", 1),
        ("  gam ", 1),
        ("nothing", 0),
        ("", 2),
    ] {
        let r = projects::list(
            &store,
            &ProjectFilter {
                search: Some(needle.into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert_eq!(r.len(), expected, "{needle:?}");
    }
    let by_description = projects::list(
        &store,
        &ProjectFilter {
            search: Some("billing".into()),
            status: Some("archived".into()),
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(
        by_description.len(),
        1,
        "search also covers the description"
    );

    // percent signs and underscores are plain text, not wildcards
    assert!(projects::list(
        &store,
        &ProjectFilter {
            search: Some("%".into()),
            ..Default::default()
        }
    )
    .unwrap()
    .is_empty());
    assert_eq!(alpha.workspace_id, ws.id);
}

#[test]
fn counts_open_tasks_and_hides_projects_of_archived_workspaces() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    for (id, status, done_at) in [
        ("t1", "todo", None),
        ("t2", "in_progress", None),
        ("t3", "done", Some("2026-11-06T09:00:00.000Z")),
    ] {
        sql(&store, "INSERT INTO tasks (id, project_id, title, status, sort_key, completed_at, created_at, updated_at) VALUES (?1, ?2, ?1, ?3, 'a', ?4, ?5, ?5)", params![id, p.id, status, done_at, format_utc_ms(T0)]);
    }
    sql(
        &store,
        "UPDATE tasks SET deleted_at = ?1 WHERE id = 't1'",
        [format_utc_ms(T0)],
    );
    let item = &projects::list(&store, &ProjectFilter::default()).unwrap()[0];
    assert_eq!(
        item.open_tasks, 1,
        "done and soft-deleted tasks do not count"
    );

    workspaces::archive(&store, &CLOCK, &ws.id).unwrap();
    assert!(projects::list(&store, &ProjectFilter::default())
        .unwrap()
        .is_empty());
}

// ---------- archive / restore / delete ----------

#[test]
fn archiving_clears_the_active_project_and_restore_does_not_reactivate() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    let archived = projects::set_status(&store, &CLOCK, &p.id, "archived").unwrap();
    assert_eq!(archived.status, "archived");
    assert_eq!(active(&store, &ws.id), None);

    let restored = projects::restore(&store, &CLOCK, &p.id).unwrap();
    assert_eq!(restored.status, "active");
    assert_eq!(
        active(&store, &ws.id),
        None,
        "the user picks the active project explicitly"
    );
    assert_eq!(
        error_of(projects::restore(&store, &CLOCK, &p.id)).code(),
        "conflict"
    );
}

#[test]
fn status_changes_are_validated_and_idempotent() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    assert_eq!(
        projects::set_status(&store, &CLOCK, &p.id, "paused")
            .unwrap()
            .status,
        "paused"
    );
    assert_eq!(
        projects::set_status(&store, &CLOCK, &p.id, "completed")
            .unwrap()
            .status,
        "completed"
    );
    let before = projects::history(&store, &p.id, 50).unwrap().len();
    projects::set_status(&store, &CLOCK, &p.id, "completed").unwrap();
    assert_eq!(
        projects::history(&store, &p.id, 50).unwrap().len(),
        before,
        "no event for a no-op"
    );
    assert_eq!(
        error_of(projects::set_status(&store, &CLOCK, &p.id, "done")).code(),
        "validation"
    );
}

#[test]
fn delete_is_soft_and_keeps_the_row_for_history() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    projects::delete(&store, &CLOCK, &p.id).unwrap();
    assert_eq!(error_of(projects::get(&store, &p.id)).code(), "not_found");
    assert!(projects::list(&store, &ProjectFilter::default())
        .unwrap()
        .is_empty());
    assert_eq!(
        scalar(
            &store,
            "SELECT COUNT(*) FROM projects WHERE deleted_at IS NOT NULL"
        ),
        1
    );
    assert_eq!(
        active(&store, &ws.id),
        None,
        "deleting the active project clears it"
    );
    assert_eq!(
        error_of(projects::delete(&store, &CLOCK, &p.id)).code(),
        "not_found"
    );
}

// ---------- active project ----------

#[test]
fn switches_the_active_project_and_the_choice_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let (ws_id, b_id) = {
        let store = Store::open(dir.path()).unwrap();
        let ws = register(&store, "Default", "Claude", "claude");
        create(&store, &ws.id, "Alpha");
        let b = create(&store, &ws.id, "Beta");
        let result = projects::set_active(&store, &CLOCK, &ws.id, Some(&b.id)).unwrap();
        assert_eq!(result.active_project_id.as_deref(), Some(b.id.as_str()));
        (ws.id, b.id)
    };
    let reopened = Store::open(dir.path()).unwrap();
    assert_eq!(active(&reopened, &ws_id), Some(b_id));
}

#[test]
fn only_valid_projects_of_the_same_workspace_can_be_activated() {
    let (_d, store, ws) = setup();
    let other = register(&store, "Profile 1", "ChatGPT", "chatgpt");
    let mine = create(&store, &ws.id, "Mine");
    let theirs = create(&store, &other.id, "Theirs");
    let archived = create(&store, &ws.id, "Old");
    projects::set_status(&store, &CLOCK, &archived.id, "archived").unwrap();

    assert_eq!(
        error_of(projects::set_active(
            &store,
            &CLOCK,
            &ws.id,
            Some(&theirs.id)
        ))
        .code(),
        "validation"
    );
    assert!(
        matches!(error_of(projects::set_active(&store, &CLOCK, &ws.id, Some(&archived.id))), CoreError::Conflict(m) if m.contains("Restore"))
    );
    assert_eq!(
        error_of(projects::set_active(&store, &CLOCK, &ws.id, Some("nope"))).code(),
        "not_found"
    );
    assert_eq!(
        error_of(projects::set_active(&store, &CLOCK, "nope", Some(&mine.id))).code(),
        "not_found"
    );
    assert_eq!(
        active(&store, &ws.id),
        Some(mine.id),
        "failed attempts change nothing"
    );
}

#[test]
fn the_active_project_can_be_cleared_and_unchanged_choices_write_no_events() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    let events = projects::history(&store, &p.id, 50).unwrap().len();
    projects::set_active(&store, &CLOCK, &ws.id, Some(&p.id)).unwrap();
    assert_eq!(projects::history(&store, &p.id, 50).unwrap().len(), events);
    let cleared = projects::set_active(&store, &CLOCK, &ws.id, None).unwrap();
    assert_eq!(cleared.active_project_id, None);
    assert_eq!(
        projects::history(&store, &p.id, 50).unwrap()[0].event_type,
        "project_deactivated"
    );
}

#[test]
fn a_running_session_blocks_switching_archiving_deleting_and_clearing() {
    let (_d, store, ws) = setup();
    let a = create(&store, &ws.id, "Alpha");
    let b = create(&store, &ws.id, "Beta");
    start_session(&store, &ws.id, &a.id);

    let blocked = [
        projects::set_active(&store, &CLOCK, &ws.id, Some(&b.id)).map(|_| ()),
        projects::set_active(&store, &CLOCK, &ws.id, None).map(|_| ()),
        projects::set_status(&store, &CLOCK, &a.id, "archived").map(|_| ()),
        projects::delete(&store, &CLOCK, &a.id),
    ];
    for r in blocked {
        let err = error_of(r);
        assert!(
            matches!(&err, CoreError::Conflict(m) if m.contains("running session")),
            "{err}"
        );
    }
    assert_eq!(active(&store, &ws.id), Some(a.id.clone()));
    assert_eq!(projects::get(&store, &a.id).unwrap().status, "active");

    stop_session(&store, &ws.id);
    projects::set_active(&store, &CLOCK, &ws.id, Some(&b.id)).unwrap();
}

// ---------- history ----------

#[test]
fn history_lists_events_newest_first() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    projects::update(
        &store,
        &FixedClock(T0 + 1000),
        &p.id,
        update_input("Alpha 2"),
    )
    .unwrap();
    projects::set_status(&store, &FixedClock(T0 + 2000), &p.id, "paused").unwrap();
    projects::set_status(&store, &FixedClock(T0 + 3000), &p.id, "archived").unwrap();
    projects::restore(&store, &FixedClock(T0 + 4000), &p.id).unwrap();

    let kinds: Vec<_> = projects::history(&store, &p.id, 50)
        .unwrap()
        .into_iter()
        .map(|e| e.event_type)
        .collect();
    assert_eq!(
        kinds,
        [
            "project_restored",
            "project_archived",
            "project_status_changed",
            "project_updated",
            "project_activated",
            "project_created"
        ]
    );
    assert_eq!(projects::history(&store, &p.id, 2).unwrap().len(), 2);
    let status_event = &projects::history(&store, &p.id, 50).unwrap()[2];
    assert_eq!(
        status_event.payload_json.as_deref(),
        Some(r#"{"from":"active","to":"paused"}"#)
    );
    assert_eq!(
        error_of(projects::history(&store, "nope", 5)).code(),
        "not_found"
    );
}

// ---------- overview ----------

fn add_tasks(store: &Store, project: &str, sprint: Option<&str>, statuses: &[&str]) {
    for (i, status) in statuses.iter().enumerate() {
        let done_at = (*status == "done").then(|| format_utc_ms(T0));
        sql(store, "INSERT INTO tasks (id, project_id, sprint_id, title, status, sort_key, completed_at, created_at, updated_at) VALUES (?1, ?2, ?3, ?1, ?4, ?5, ?6, ?7, ?7)",
            params![format!("{project}-{sprint:?}-{i}"), project, sprint, status, format!("a{i}"), done_at, format_utc_ms(T0)]);
    }
}

#[test]
fn overview_summarizes_tasks_sprint_last_session_and_repository() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    sql(&store, "INSERT INTO sprints (id, project_id, sprint_number, name, goal, status, start_on, end_on, created_at, updated_at) VALUES ('sp1', ?1, 1, 'Sprint 1', 'Ship it', 'active', '2026-11-02', '2026-11-13', ?2, ?2)", params![p.id, format_utc_ms(T0)]);
    add_tasks(&store, &p.id, Some("sp1"), &["done", "done", "in_progress"]);
    add_tasks(&store, &p.id, None, &["todo", "blocked"]);
    sql(&store, "INSERT INTO git_repositories (id, project_id, local_path, created_at, updated_at) VALUES ('g', ?1, 'C:/code/alpha', ?2, ?2)", params![p.id, format_utc_ms(T0)]);
    sql(&store, "INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, ended_at, last_heartbeat_at, end_reason, summary, next_action, created_at) VALUES ('old', ?1, ?2, 'completed', ?3, ?4, ?4, 'user', 'Did the thing', 'Write the tests', ?3)",
        params![ws.id, p.id, format_utc_ms(T0 - 7_200_000), format_utc_ms(T0 - 7_200_000 + 5_400_000)]);

    let o = projects::overview(&store, &p.id).unwrap();
    assert!(o.is_active);
    assert_eq!(
        (
            o.tasks.todo,
            o.tasks.in_progress,
            o.tasks.blocked,
            o.tasks.done,
            o.tasks.total,
            o.tasks.open
        ),
        (1, 1, 1, 2, 5, 3)
    );
    let sprint = o.sprint.unwrap();
    assert_eq!(
        (
            sprint.name.as_str(),
            sprint.total_tasks,
            sprint.done_tasks,
            sprint.completion_percent
        ),
        ("Sprint 1", 3, 2, 67)
    );
    assert_eq!(o.next_action.as_deref(), Some("Write the tests"));
    let last = o.last_session.unwrap();
    assert_eq!(
        last.duration_seconds, 5400,
        "derived from the stored instants"
    );
    assert_eq!(last.session.summary.as_deref(), Some("Did the thing"));
    assert_eq!(o.repository_path.as_deref(), Some("C:/code/alpha"));
    assert_eq!(
        (o.workspace.name.as_str(), o.workspace.provider_id.as_str()),
        ("Claude (work)", "claude")
    );
}

#[test]
fn overview_of_an_empty_project_has_no_sprint_no_session_and_no_division_by_zero() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    let o = projects::overview(&store, &p.id).unwrap();
    assert_eq!((o.tasks.total, o.tasks.open), (0, 0));
    assert!(
        o.sprint.is_none()
            && o.last_session.is_none()
            && o.next_action.is_none()
            && o.repository_path.is_none()
    );

    sql(&store, "INSERT INTO sprints (id, project_id, sprint_number, name, status, start_on, created_at, updated_at) VALUES ('empty', ?1, 1, 'Empty', 'active', '2026-11-02', ?2, ?2)", params![p.id, format_utc_ms(T0)]);
    let sprint = projects::overview(&store, &p.id).unwrap().sprint.unwrap();
    assert_eq!((sprint.total_tasks, sprint.completion_percent), (0, 0));
    assert_eq!(
        error_of(projects::overview(&store, "nope")).code(),
        "not_found"
    );
}

#[test]
fn a_running_session_is_not_the_last_session() {
    let (_d, store, ws) = setup();
    let p = create(&store, &ws.id, "Alpha");
    start_session(&store, &ws.id, &p.id);
    assert!(projects::overview(&store, &p.id)
        .unwrap()
        .last_session
        .is_none());
}
