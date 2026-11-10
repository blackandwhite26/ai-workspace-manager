use awm_core::clock::{format_utc_ms, FixedClock};
use awm_core::service::handoff::handoff_context;
use awm_core::service::notes::{self, NoteInput};
use awm_core::service::projects::{self, CreateProjectInput};
use awm_core::service::workspaces::{self, RegisterInput};
use awm_core::Store;
use rusqlite::params;

const T0: i64 = 1_793_952_000_000; // 2026-11-06T08:00:00Z

fn setup() -> (tempfile::TempDir, Store, String, String) {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let clock = FixedClock(T0);
    let ws = workspaces::register(
        &store,
        &clock,
        RegisterInput {
            name: "Claude (work)".into(),
            provider_id: "claude".into(),
            chrome_profile_directory: "Default".into(),
            chrome_profile_name: None,
            account_label: None,
        },
    )
    .unwrap();
    let p = projects::create(
        &store,
        &clock,
        CreateProjectInput {
            workspace_id: ws.id.clone(),
            name: "Folya API".into(),
            description: Some("Billing API for the Folya app".into()),
            priority: Some("high".into()),
            current_phase: Some("development".into()),
            started_on: None,
            target_on: None,
        },
    )
    .unwrap();
    (dir, store, ws.id, p.id)
}

fn note(kind: &str, body: &str) -> NoteInput {
    NoteInput {
        kind: kind.into(),
        body_md: body.into(),
    }
}

fn err_code<T: std::fmt::Debug>(r: Result<T, awm_core::CoreError>) -> &'static str {
    r.unwrap_err().code()
}

// ---------- notes ----------

#[test]
fn notes_are_created_listed_newest_first_updated_and_deleted() {
    let (_d, store, _ws, p) = setup();
    let first = notes::create(
        &store,
        &FixedClock(T0),
        &p,
        note("decision", "# Use SQLite\nBecause local-first."),
    )
    .unwrap();
    let second = notes::create(
        &store,
        &FixedClock(T0 + 1000),
        &p,
        note("blocker", "Waiting on the API key"),
    )
    .unwrap();
    let ids: Vec<_> = notes::list(&store, &p)
        .unwrap()
        .into_iter()
        .map(|n| n.id)
        .collect();
    assert_eq!(ids, [second.id.clone(), first.id.clone()]);

    let edited = notes::update(
        &store,
        &FixedClock(T0 + 5000),
        &first.id,
        note("note", "Changed my mind"),
    )
    .unwrap();
    assert_eq!(
        (edited.kind.as_str(), edited.body_md.as_str()),
        ("note", "Changed my mind")
    );
    assert_eq!(edited.created_at, "2026-11-06T08:00:00.000Z");
    assert_eq!(edited.updated_at, "2026-11-06T08:00:05.000Z");
    assert_eq!(
        notes::list(&store, &p).unwrap()[0].id,
        first.id,
        "edited notes move to the top"
    );

    notes::delete(&store, &second.id).unwrap();
    assert_eq!(notes::list(&store, &p).unwrap().len(), 1);
    assert_eq!(err_code(notes::delete(&store, &second.id)), "not_found");
}

#[test]
fn notes_keep_markdown_exactly_as_written() {
    let (_d, store, _ws, p) = setup();
    let body = "# Title\n\n- item *one*\n- `code`\n\n<script>alert(1)</script> [link](javascript:alert(1))\n";
    let saved = notes::create(&store, &FixedClock(T0), &p, note("note", body)).unwrap();
    assert_eq!(
        saved.body_md, body,
        "sanitizing happens when rendering, never by rewriting the user's text"
    );
}

#[test]
fn notes_are_validated() {
    let (_d, store, _ws, p) = setup();
    let clock = FixedClock(T0);
    assert_eq!(
        err_code(notes::create(&store, &clock, &p, note("memo", "x"))),
        "validation"
    );
    assert_eq!(
        err_code(notes::create(&store, &clock, &p, note("note", "   \n  "))),
        "validation"
    );
    assert_eq!(
        err_code(notes::create(
            &store,
            &clock,
            &p,
            note("note", &"x".repeat(20_001))
        )),
        "validation"
    );
    assert_eq!(
        err_code(notes::create(&store, &clock, &p, note("note", "bell\u{7}"))),
        "validation"
    );
    notes::create(&store, &clock, &p, note("note", &"x".repeat(20_000))).unwrap();
    assert_eq!(
        err_code(notes::create(&store, &clock, "nope", note("note", "x"))),
        "not_found"
    );
    assert_eq!(
        err_code(notes::update(&store, &clock, "nope", note("note", "x"))),
        "not_found"
    );
    assert_eq!(err_code(notes::list(&store, "nope")), "not_found");
}

// ---------- handoff ----------

fn sql(store: &Store, query: &str, args: impl rusqlite::Params) {
    store.with_conn(|c| Ok(c.execute(query, args)?)).unwrap();
}

#[test]
fn handoff_context_reads_well_and_is_complete() {
    let (_d, store, ws, p) = setup();
    let clock = FixedClock(T0);
    sql(&store, "INSERT INTO sprints (id, project_id, sprint_number, name, goal, status, start_on, end_on, created_at, updated_at) VALUES ('sp', ?1, 1, 'Sprint 1', 'Ship invoices', 'active', '2026-11-02', '2026-11-13', ?2, ?2)", params![p, format_utc_ms(T0)]);
    for (i, (title, status, priority)) in [
        ("Add invoice PDF export", "todo", "medium"),
        ("Fix rounding bug", "in_progress", "urgent"),
        ("Wait for payment sandbox", "blocked", "high"),
        ("Set up CI", "done", "low"),
    ]
    .iter()
    .enumerate()
    {
        let done = (*status == "done").then(|| format_utc_ms(T0));
        sql(&store, "INSERT INTO tasks (id, project_id, sprint_id, title, status, priority, sort_key, completed_at, created_at, updated_at) VALUES (?1, ?2, 'sp', ?3, ?4, ?5, ?6, ?7, ?8, ?8)",
            params![format!("t{i}"), p, title, status, priority, format!("a{i}"), done, format_utc_ms(T0)]);
    }
    sql(&store, "INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, ended_at, last_heartbeat_at, end_reason, summary, next_action, created_at) VALUES ('s', ?1, ?2, 'completed', ?3, ?4, ?4, 'user', 'Reworked totals', 'Fix rounding in invoice totals', ?3)",
        params![ws, p, format_utc_ms(T0 - 5_400_000), format_utc_ms(T0)]);
    notes::create(
        &store,
        &clock,
        &p,
        note("blocker", "Payment sandbox keys not issued\nasked support"),
    )
    .unwrap();
    notes::create(
        &store,
        &clock,
        &p,
        note("decision", "Money is stored in cents"),
    )
    .unwrap();
    notes::create(
        &store,
        &FixedClock(T0 + 10),
        &p,
        note(
            "handoff",
            "The invoice module is in src/billing.\nStart with the failing test.",
        ),
    )
    .unwrap();
    notes::create(
        &store,
        &clock,
        &p,
        note("note", "Private scratch text that must not leak"),
    )
    .unwrap();

    let text = handoff_context(&store, &p).unwrap();
    println!("-----\n{text}-----");
    let expected = "\
# Project handoff: Folya API
Workspace: Claude (work) | Provider: Claude
Status: active | Phase: development | Priority: high

Billing API for the Folya app

Sprint: Sprint 1 (1/4 tasks done, 25%). Goal: Ship invoices

Last session: 2026-11-06 (1h 30m): Reworked totals
Next action: Fix rounding in invoice totals

## Open tasks (3)
- [in progress] (urgent) Fix rounding bug
- [blocked] (high) Wait for payment sandbox
- [todo] (medium) Add invoice PDF export

## Blockers
- Payment sandbox keys not issued

## Decisions
- Money is stored in cents

## Handoff note
The invoice module is in src/billing.
Start with the failing test.
";
    assert_eq!(text, expected);
    assert!(!text.contains("scratch"), "plain notes are not included");
}

#[test]
fn handoff_context_for_a_brand_new_project_is_still_useful() {
    let (_d, store, _ws, p) = setup();
    let text = handoff_context(&store, &p).unwrap();
    assert!(text.starts_with("# Project handoff: Folya API\n"));
    assert!(text.contains("Next action: not set"));
    assert!(text.contains("## Open tasks (0)\nNone"));
    assert!(!text.contains("Sprint:") && !text.contains("Last session:"));
    assert_eq!(err_code(handoff_context(&store, "nope")), "not_found");
}

#[test]
fn handoff_context_caps_long_lists_and_texts() {
    let (_d, store, _ws, p) = setup();
    for i in 0..20 {
        sql(&store, "INSERT INTO tasks (id, project_id, title, sort_key, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![format!("t{i}"), p, format!("Task {i:02}"), format!("a{i:02}"), format_utc_ms(T0)]);
    }
    notes::create(
        &store,
        &FixedClock(T0),
        &p,
        note("handoff", &"y".repeat(5000)),
    )
    .unwrap();
    let text = handoff_context(&store, &p).unwrap();
    assert!(text.contains("## Open tasks (20)"));
    assert_eq!(text.matches("\n- [todo]").count(), 15);
    assert!(text.contains("… and 5 more"));
    assert!(text.contains(&format!("{}…", "y".repeat(1500))) && !text.contains(&"y".repeat(1501)));
}
