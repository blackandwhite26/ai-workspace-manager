//! US-0106: every invariant in docs/DATABASE.md has a negative test, so UI bugs cannot corrupt data.
mod common;
use common::*;
use rusqlite::params;

// ---------- sessions ----------

#[test]
fn second_running_session_in_a_workspace_is_rejected() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    session(&c, "s1", "w1", "p1", None).unwrap();
    assert_rejected(
        session(&c, "s2", "w1", "p1", None),
        "UNIQUE constraint failed",
    );
}

#[test]
fn running_sessions_in_different_workspaces_are_allowed() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    ws_with_active_project(&c, "w2", "p2", "Profile 1");
    session(&c, "s1", "w1", "p1", None).unwrap();
    session(&c, "s2", "w2", "p2", None).unwrap();
}

#[test]
fn a_new_session_is_allowed_after_the_previous_one_stops() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    session(&c, "s1", "w1", "p1", None).unwrap();
    stop_session(&c, "s1").unwrap();
    session(&c, "s2", "w1", "p1", None).unwrap();
}

#[test]
fn session_start_requires_the_workspaces_active_project() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    project(&c, "p1", "w1");
    // p1 exists but is not active
    assert_rejected(session(&c, "s1", "w1", "p1", None), "project is not active");
}

#[test]
fn session_cannot_use_another_workspaces_project() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    workspace(&c, "w2", "Profile 1");
    assert!(session(&c, "s1", "w2", "p1", None).is_err());
}

#[test]
fn session_cannot_reference_a_task_of_another_project() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    project(&c, "p2", "w1");
    task(&c, "t2", "p2", None).unwrap();
    assert_rejected(
        session(&c, "s1", "w1", "p1", Some("t2")),
        "FOREIGN KEY constraint failed",
    );
}

#[test]
fn switching_projects_is_blocked_while_a_session_runs_and_allowed_after() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    project(&c, "p2", "w1");
    session(&c, "s1", "w1", "p1", None).unwrap();
    assert_rejected(activate(&c, "w1", "p2"), "stop the running session");
    stop_session(&c, "s1").unwrap();
    activate(&c, "w1", "p2").unwrap();
}

#[test]
fn archiving_or_deleting_a_project_is_blocked_while_a_session_runs() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    session(&c, "s1", "w1", "p1", None).unwrap();
    assert_rejected(
        c.execute("UPDATE projects SET status='archived' WHERE id='p1'", []),
        "running session",
    );
    assert_rejected(
        c.execute("UPDATE projects SET deleted_at=?1 WHERE id='p1'", [TS]),
        "running session",
    );

    stop_session(&c, "s1").unwrap();
    c.execute("UPDATE projects SET status='archived' WHERE id='p1'", [])
        .unwrap();
    let active: Option<String> = c
        .query_row(
            "SELECT active_project_id FROM workspace_project_state WHERE workspace_id='w1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(active, None, "archiving clears the active project");
}

#[test]
fn session_time_rules() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    // running with an end time
    assert_rejected(
        c.execute("INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, ended_at, last_heartbeat_at, created_at)
                   VALUES ('a','w1','p1','running',?1,?2,?1,?1)", params![TS, LATER]),
        "CHECK constraint failed");
    // completed without an end time
    assert_rejected(
        c.execute("INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, last_heartbeat_at, created_at)
                   VALUES ('b','w1','p1','completed',?1,?1,?1)", params![TS]),
        "CHECK constraint failed");
    // ends before it starts
    assert_rejected(
        c.execute("INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, ended_at, last_heartbeat_at, created_at)
                   VALUES ('c','w1','p1','completed',?2,?1,?2,?2)", params![TS, LATER]),
        "CHECK constraint failed");
}

#[test]
fn a_task_referenced_by_a_session_cannot_be_hard_deleted() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    session(&c, "s1", "w1", "p1", Some("t1")).unwrap();
    assert_rejected(
        c.execute("DELETE FROM tasks WHERE id='t1'", []),
        "FOREIGN KEY constraint failed",
    );
}

// ---------- active project ----------

#[test]
fn active_project_must_belong_to_the_workspace() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    workspace(&c, "w2", "Profile 1");
    project(&c, "p2", "w2");
    assert_rejected(activate(&c, "w1", "p2"), "FOREIGN KEY constraint failed");
}

// ---------- sprints and tasks ----------

#[test]
fn only_one_active_sprint_per_project() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    project(&c, "p2", "w1");
    sprint(&c, "s1", "p1", 1, "active").unwrap();
    assert_rejected(
        sprint(&c, "s2", "p1", 2, "active"),
        "UNIQUE constraint failed",
    );
    sprint(&c, "s3", "p2", 1, "active").unwrap(); // other project is fine
    c.execute(
        "UPDATE sprints SET status='completed', completed_at=?1 WHERE id='s1'",
        [TS],
    )
    .unwrap();
    sprint(&c, "s4", "p1", 3, "active").unwrap(); // allowed once the first completes
}

#[test]
fn sprint_numbers_are_unique_per_project() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    sprint(&c, "s1", "p1", 1, "planned").unwrap();
    assert_rejected(
        sprint(&c, "s2", "p1", 1, "planned"),
        "UNIQUE constraint failed",
    );
}

#[test]
fn sprint_date_rules() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    assert_rejected(
        c.execute("INSERT INTO sprints (id, project_id, sprint_number, name, start_on, end_on, created_at, updated_at)
                   VALUES ('x','p1',1,'S','2026-11-20','2026-11-09',?1,?1)", [TS]),
        "CHECK constraint failed");
    assert_rejected(
        c.execute("INSERT INTO sprints (id, project_id, sprint_number, name, status, created_at, updated_at)
                   VALUES ('y','p1',2,'S','active',?1,?1)", [TS]),
        "CHECK constraint failed");
}

#[test]
fn a_task_cannot_reference_a_sprint_of_another_project() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    project(&c, "p2", "w1");
    sprint(&c, "sp2", "p2", 1, "planned").unwrap();
    assert_rejected(
        task(&c, "t1", "p1", Some("sp2")),
        "FOREIGN KEY constraint failed",
    );
    task(&c, "t2", "p2", Some("sp2")).unwrap();
}

#[test]
fn done_tasks_need_a_completion_time_and_only_done_tasks_have_one() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    assert_rejected(
        c.execute("UPDATE tasks SET status='done' WHERE id='t1'", []),
        "CHECK constraint failed",
    );
    c.execute(
        "UPDATE tasks SET status='done', completed_at=?1 WHERE id='t1'",
        [LATER],
    )
    .unwrap();
    assert_rejected(
        c.execute("UPDATE tasks SET status='todo' WHERE id='t1'", []),
        "CHECK constraint failed",
    );
}

#[test]
fn labels_cannot_cross_projects() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    project(&c, "p2", "w1");
    task(&c, "t1", "p1", None).unwrap();
    c.execute(
        "INSERT INTO labels (id, project_id, name) VALUES ('l2','p2','urgent')",
        [],
    )
    .unwrap();
    assert_rejected(
        c.execute(
            "INSERT INTO task_labels (task_id, label_id, project_id) VALUES ('t1','l2','p1')",
            [],
        ),
        "FOREIGN KEY constraint failed",
    );
}

// ---------- enums and formats ----------

#[test]
fn enum_columns_reject_unknown_values() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    for (sql, what) in [
        ("UPDATE tasks SET status='wip' WHERE id='t1'", "task status"),
        (
            "UPDATE tasks SET priority='critical' WHERE id='t1'",
            "task priority",
        ),
        ("UPDATE tasks SET type='chore' WHERE id='t1'", "task type"),
        (
            "UPDATE projects SET status='done' WHERE id='p1'",
            "project status",
        ),
        (
            "UPDATE projects SET priority='asap' WHERE id='p1'",
            "project priority",
        ),
        (
            "UPDATE projects SET current_phase='coding' WHERE id='p1'",
            "project phase",
        ),
    ] {
        assert!(c.execute(sql, []).is_err(), "{what} should be rejected");
    }
    c.execute(
        "UPDATE projects SET current_phase='bug_fixing' WHERE id='p1'",
        [],
    )
    .unwrap();
}

#[test]
fn timestamps_and_dates_must_use_the_canonical_format() {
    let c = fresh();
    assert_rejected(
        c.execute("INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
                   VALUES ('w','W','claude','Default','2026-11-07 10:00:00',?1)", [TS]),
        "CHECK constraint failed");
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    assert_rejected(
        c.execute("UPDATE tasks SET due_on='07/11/2026' WHERE id='t1'", []),
        "CHECK constraint failed",
    );
    c.execute("UPDATE tasks SET due_on='2026-11-30' WHERE id='t1'", [])
        .unwrap();
}

#[test]
fn chrome_profile_directory_must_match_the_strict_pattern() {
    let c = fresh();
    let try_profile = |dir: &str| {
        c.execute(
            "INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
             VALUES (?1,'W','claude',?1,?2,?2)", params![dir, TS])
    };
    for bad in [
        "Profile 1; calc",
        "../Default",
        "Profile",
        "profile 1",
        "",
        "Profile 1\\x",
    ] {
        assert!(try_profile(bad).is_err(), "{bad:?} should be rejected");
    }
    for good in ["Default", "Profile 1", "Profile 12", "Guest Profile"] {
        try_profile(good).unwrap_or_else(|e| panic!("{good:?} should be accepted: {e}"));
    }
}

// ---------- uniqueness ----------

#[test]
fn one_active_workspace_per_chrome_profile() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    assert_rejected(
        c.execute("INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
                   VALUES ('w2','W2','claude','Default',?1,?1)", [TS]),
        "UNIQUE constraint failed");
    c.execute(
        "UPDATE ai_workspaces SET archived_at=?1 WHERE id='w1'",
        [TS],
    )
    .unwrap();
    c.execute("INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
               VALUES ('w2','W2','claude','Default',?1,?1)", [TS]).unwrap();
}

#[test]
fn project_names_are_unique_per_workspace_ignoring_case_and_deleted_projects() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    workspace(&c, "w2", "Profile 1");
    let add = |id: &str, ws: &str, name: &str| {
        c.execute(
        "INSERT INTO projects (id, workspace_id, name, created_at, updated_at) VALUES (?1,?2,?3,?4,?4)",
        params![id, ws, name, TS])
    };
    add("p1", "w1", "Folya API").unwrap();
    assert_rejected(add("p2", "w1", "folya api"), "UNIQUE constraint failed");
    add("p3", "w2", "Folya API").unwrap(); // different workspace
    c.execute("UPDATE projects SET deleted_at=?1 WHERE id='p1'", [TS])
        .unwrap();
    add("p4", "w1", "Folya API").unwrap(); // name is free after soft delete
}

#[test]
fn one_repository_per_project_and_one_extension_registration_per_workspace() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    let repo = |id: &str| {
        c.execute(
        "INSERT INTO git_repositories (id, project_id, local_path, created_at, updated_at) VALUES (?1,'p1','C:/repo',?2,?2)",
        params![id, TS])
    };
    repo("g1").unwrap();
    assert_rejected(repo("g2"), "UNIQUE constraint failed");

    let reg = |id: &str, install: &str| {
        c.execute(
        "INSERT INTO extension_registrations (id, install_id, workspace_id, status, created_at) VALUES (?1,?2,'w1','paired',?3)",
        params![id, install, TS])
    };
    reg("r1", "i1").unwrap();
    assert_rejected(reg("r2", "i2"), "UNIQUE constraint failed");
}

// ---------- quota ----------

#[test]
fn a_reset_time_must_state_where_it_came_from() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    let ev = |id: &str, kind: &str, reset: Option<&str>, key: Option<&str>| {
        c.execute(
        "INSERT INTO quota_events (id, workspace_id, status, detected_at, expected_reset_at, reset_kind, source, dedupe_key, created_at)
         VALUES (?1,'w1','limit_reached',?2,?3,?4,'manual',?5,?2)",
        params![id, TS, reset, kind, key])
    };
    assert_rejected(
        ev("e1", "unknown", Some(LATER), None),
        "CHECK constraint failed",
    );
    ev("e2", "manual", Some(LATER), None).unwrap();
    ev("e3", "unknown", None, None).unwrap(); // no reset known is fine
                                              // duplicate detections are deduplicated per workspace
    ev("e4", "manual", None, Some("k1")).unwrap();
    assert_rejected(
        ev("e5", "manual", None, Some("k1")),
        "UNIQUE constraint failed",
    );
}

#[test]
fn quota_status_enum_is_enforced() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    assert!(c
        .execute(
            "INSERT INTO quota_events (id, workspace_id, status, detected_at, source, created_at)
         VALUES ('e','w1','exhausted',?1,'manual',?1)",
            [TS]
        )
        .is_err());
}

// ---------- triggers ----------

#[test]
fn updated_at_is_refreshed_when_a_row_changes() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    c.execute("UPDATE tasks SET title='Renamed' WHERE id='t1'", [])
        .unwrap();
    let updated: String = c
        .query_row("SELECT updated_at FROM tasks WHERE id='t1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_ne!(updated, TS);
    assert!(
        updated.ends_with('Z') && updated.len() >= 20,
        "canonical format: {updated}"
    );
}

#[test]
fn foreign_keys_are_actually_enforced() {
    let c = fresh();
    assert_rejected(
        c.execute("INSERT INTO projects (id, workspace_id, name, created_at, updated_at) VALUES ('p','nope','P',?1,?1)", [TS]),
        "FOREIGN KEY constraint failed");
}
