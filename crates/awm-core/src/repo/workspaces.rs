use crate::error::CoreResult;
use rusqlite::{params, Connection, OptionalExtension, Row, Transaction};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub provider_id: String,
    pub provider_account_label: Option<String>,
    pub plan_tier: Option<String>,
    pub chrome_profile_directory: String,
    pub chrome_profile_name: Option<String>,
    pub is_enabled: bool,
    pub monitoring_enabled: bool,
    pub created_at: String,
    pub updated_at: String,
}

const COLUMNS: &str =
    "id, name, provider_id, provider_account_label, plan_tier, chrome_profile_directory, \
                       chrome_profile_name, is_enabled, monitoring_enabled, created_at, updated_at";

fn map(r: &Row<'_>) -> rusqlite::Result<Workspace> {
    Ok(Workspace {
        id: r.get(0)?,
        name: r.get(1)?,
        provider_id: r.get(2)?,
        provider_account_label: r.get(3)?,
        plan_tier: r.get(4)?,
        chrome_profile_directory: r.get(5)?,
        chrome_profile_name: r.get(6)?,
        is_enabled: r.get::<_, i64>(7)? == 1,
        monitoring_enabled: r.get::<_, i64>(8)? == 1,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

pub struct NewWorkspace<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub provider_id: &'a str,
    pub account_label: Option<&'a str>,
    pub chrome_profile_directory: &'a str,
    pub chrome_profile_name: Option<&'a str>,
    pub now: &'a str,
}

/// Inserts the workspace and its (empty) active-project state row.
pub fn insert(tx: &Transaction<'_>, w: &NewWorkspace<'_>) -> CoreResult<()> {
    tx.execute(
        "INSERT INTO ai_workspaces (id, name, provider_id, provider_account_label, chrome_profile_directory, chrome_profile_name, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)",
        params![w.id, w.name, w.provider_id, w.account_label, w.chrome_profile_directory, w.chrome_profile_name, w.now],
    )?;
    tx.execute(
        "INSERT INTO workspace_project_state (workspace_id, active_project_id, updated_at) VALUES (?1, NULL, ?2)",
        params![w.id, w.now],
    )?;
    Ok(())
}

pub fn list_active(conn: &Connection) -> CoreResult<Vec<Workspace>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {COLUMNS} FROM ai_workspaces WHERE archived_at IS NULL ORDER BY created_at, name"
    ))?;
    let rows = stmt.query_map([], map)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: &str) -> CoreResult<Option<Workspace>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM ai_workspaces WHERE id = ?1 AND archived_at IS NULL"),
            [id],
            map,
        )
        .optional()?)
}

pub fn find_by_profile(conn: &Connection, directory: &str) -> CoreResult<Option<Workspace>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM ai_workspaces WHERE chrome_profile_directory = ?1 AND archived_at IS NULL"),
            [directory],
            map,
        )
        .optional()?)
}

pub fn update(
    conn: &Connection,
    id: &str,
    name: &str,
    provider_id: &str,
    account_label: Option<&str>,
    now: &str,
) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE ai_workspaces SET name = ?2, provider_id = ?3, provider_account_label = ?4, updated_at = ?5
         WHERE id = ?1 AND archived_at IS NULL",
        params![id, name, provider_id, account_label, now],
    )?)
}

pub fn set_enabled(conn: &Connection, id: &str, enabled: bool, now: &str) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE ai_workspaces SET is_enabled = ?2, updated_at = ?3 WHERE id = ?1 AND archived_at IS NULL",
        params![id, enabled, now],
    )?)
}

pub fn archive(conn: &Connection, id: &str, now: &str) -> CoreResult<usize> {
    Ok(conn.execute("UPDATE ai_workspaces SET archived_at = ?2, updated_at = ?2 WHERE id = ?1 AND archived_at IS NULL", params![id, now])?)
}

pub fn has_running_session(conn: &Connection, id: &str) -> CoreResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM work_sessions WHERE workspace_id = ?1 AND status = 'running'",
        [id],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn count_projects(conn: &Connection, id: &str) -> CoreResult<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM projects WHERE workspace_id = ?1 AND deleted_at IS NULL",
        [id],
        |r| r.get(0),
    )?)
}
