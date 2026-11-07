#![allow(dead_code)]
use awm_core::{db, migrations};
use rusqlite::{params, Connection};

pub const TS: &str = "2026-11-07T10:00:00.000Z";
pub const LATER: &str = "2026-11-07T11:00:00.000Z";

pub fn fresh() -> Connection {
    let mut conn = db::open_in_memory().unwrap();
    migrations::migrate(&mut conn, |_, _| Ok(())).unwrap();
    conn
}

/// Asserts the statement failed and the message mentions `fragment`.
pub fn assert_rejected<T: std::fmt::Debug>(res: rusqlite::Result<T>, fragment: &str) {
    match res {
        Ok(v) => panic!("expected rejection containing {fragment:?}, but it succeeded: {v:?}"),
        Err(e) => {
            let msg = e.to_string();
            assert!(
                msg.contains(fragment),
                "expected {fragment:?} in error, got: {msg}"
            );
        }
    }
}

pub fn workspace(c: &Connection, id: &str, profile: &str) {
    c.execute(
        "INSERT INTO ai_workspaces (id, name, provider_id, chrome_profile_directory, created_at, updated_at)
         VALUES (?1, ?2, 'claude', ?3, ?4, ?4)",
        params![id, format!("Workspace {id}"), profile, TS],
    )
    .unwrap();
    c.execute(
        "INSERT INTO workspace_project_state (workspace_id, active_project_id, updated_at) VALUES (?1, NULL, ?2)",
        params![id, TS],
    )
    .unwrap();
}

pub fn project(c: &Connection, id: &str, ws: &str) {
    c.execute(
        "INSERT INTO projects (id, workspace_id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4)",
        params![id, ws, format!("Project {id}"), TS],
    )
    .unwrap();
}

pub fn activate(c: &Connection, ws: &str, project: &str) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE workspace_project_state SET active_project_id = ?2 WHERE workspace_id = ?1",
        params![ws, project],
    )
}

pub fn sprint(
    c: &Connection,
    id: &str,
    project: &str,
    number: i64,
    status: &str,
) -> rusqlite::Result<usize> {
    c.execute(
        "INSERT INTO sprints (id, project_id, sprint_number, name, status, start_on, end_on, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, '2026-11-09', '2026-11-20', ?6, ?6)",
        params![id, project, number, format!("Sprint {number}"), status, TS],
    )
}

pub fn task(
    c: &Connection,
    id: &str,
    project: &str,
    sprint: Option<&str>,
) -> rusqlite::Result<usize> {
    c.execute(
        "INSERT INTO tasks (id, project_id, sprint_id, title, sort_key, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'a0', ?5, ?5)",
        params![id, project, sprint, format!("Task {id}"), TS],
    )
}

pub fn session(
    c: &Connection,
    id: &str,
    ws: &str,
    project: &str,
    task: Option<&str>,
) -> rusqlite::Result<usize> {
    c.execute(
        "INSERT INTO work_sessions (id, workspace_id, project_id, task_id, started_at, last_heartbeat_at, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?5)",
        params![id, ws, project, task, TS],
    )
}

pub fn stop_session(c: &Connection, id: &str) -> rusqlite::Result<usize> {
    c.execute(
        "UPDATE work_sessions SET status = 'completed', ended_at = ?2, end_reason = 'user' WHERE id = ?1",
        params![id, LATER],
    )
}

/// One workspace with one active project, ready for sprint/task/session tests.
pub fn ws_with_active_project(c: &Connection, ws: &str, project_id: &str, profile: &str) {
    workspace(c, ws, profile);
    project(c, project_id, ws);
    activate(c, ws, project_id).unwrap();
}
