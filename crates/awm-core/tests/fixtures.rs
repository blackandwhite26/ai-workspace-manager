use awm_core::clock::FixedClock;
use awm_core::fixtures::{clear_all, seed_dev, SeedReport};
use awm_core::{CoreError, Store};

const NOW: i64 = 1_793_952_000_000; // 2026-11-06T08:00:00Z

fn count(store: &Store, sql: &str) -> i64 {
    store
        .with_conn(|c| Ok(c.query_row(sql, [], |r| r.get(0))?))
        .unwrap()
}

#[test]
fn seeds_six_workspaces_with_realistic_data_under_all_constraints() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    let report = seed_dev(&store, &FixedClock(NOW)).unwrap();

    assert_eq!(
        report,
        SeedReport {
            workspaces: 6,
            projects: 7,
            sprints: 7,
            tasks: 35,
            sessions: 7
        }
    );
    assert_eq!(count(&store, "SELECT COUNT(*) FROM ai_workspaces"), 6);
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(DISTINCT provider_id) FROM ai_workspaces"
        ),
        6
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM workspace_project_state WHERE active_project_id IS NOT NULL"
        ),
        6
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM work_sessions WHERE status = 'running'"
        ),
        1
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM workspace_quota_state WHERE status = 'limit_reached'"
        ),
        1
    );
    assert_eq!(
        count(
            &store,
            "SELECT COUNT(*) FROM tasks WHERE status = 'done' AND completed_at IS NOT NULL"
        ),
        14
    );
}

#[test]
fn refuses_to_mix_samples_into_a_database_that_already_has_workspaces() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    seed_dev(&store, &FixedClock(NOW)).unwrap();
    let err = seed_dev(&store, &FixedClock(NOW)).unwrap_err();
    assert!(matches!(err, CoreError::Conflict(_)));
    assert_eq!(
        count(&store, "SELECT COUNT(*) FROM ai_workspaces"),
        6,
        "nothing was added"
    );
}

#[test]
fn cleanup_empties_workspace_data_but_keeps_providers_and_allows_reseeding() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    seed_dev(&store, &FixedClock(NOW)).unwrap();
    clear_all(&store).unwrap();
    for table in [
        "ai_workspaces",
        "projects",
        "sprints",
        "tasks",
        "work_sessions",
        "quota_events",
    ] {
        assert_eq!(
            count(&store, &format!("SELECT COUNT(*) FROM {table}")),
            0,
            "{table}"
        );
    }
    assert_eq!(count(&store, "SELECT COUNT(*) FROM providers"), 7);
    seed_dev(&store, &FixedClock(NOW)).unwrap();
}

#[test]
fn seeded_projects_have_working_overviews_and_handoff_text() {
    use awm_core::repo::projects::ProjectFilter;
    use awm_core::service::{handoff, projects};
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(dir.path()).unwrap();
    seed_dev(&store, &FixedClock(NOW)).unwrap();

    let list = projects::list(&store, &ProjectFilter::default()).unwrap();
    assert_eq!(list.len(), 7);
    let first = list
        .iter()
        .find(|p| p.is_active && p.workspace_name.starts_with("Claude"))
        .unwrap();
    assert_eq!(first.open_tasks, 3);

    let o = projects::overview(&store, &first.project.id).unwrap();
    assert_eq!((o.tasks.total, o.tasks.done, o.tasks.open), (5, 2, 3));
    assert_eq!(o.sprint.as_ref().map(|s| s.completion_percent), Some(40));
    assert_eq!(o.next_action.as_deref(), Some("Implement the core flow"));
    let text = handoff::handoff_context(&store, &first.project.id).unwrap();
    assert!(
        text.contains("Sprint 1 (2/5 tasks done, 40%)")
            && text.contains("[in progress] (urgent) Implement the core flow")
    );
}
