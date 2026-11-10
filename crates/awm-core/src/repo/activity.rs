use crate::error::CoreResult;
use rusqlite::{params, Connection};
use serde::Serialize;

pub struct NewEvent<'a> {
    pub id: &'a str,
    pub workspace_id: Option<&'a str>,
    pub project_id: Option<&'a str>,
    pub entity_type: &'a str,
    pub entity_id: Option<&'a str>,
    pub event_type: &'a str,
    /// Small JSON object. Never user-written text such as notes or task titles.
    pub payload_json: Option<&'a str>,
    pub at: &'a str,
}

pub fn record(conn: &Connection, e: &NewEvent<'_>) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO activity_events (id, workspace_id, project_id, entity_type, entity_id, event_type, payload_json, occurred_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![e.id, e.workspace_id, e.project_id, e.entity_type, e.entity_id, e.event_type, e.payload_json, e.at],
    )?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityEvent {
    pub id: String,
    pub workspace_id: Option<String>,
    pub project_id: Option<String>,
    pub entity_type: String,
    pub entity_id: Option<String>,
    pub event_type: String,
    pub payload_json: Option<String>,
    pub occurred_at: String,
}

pub fn list_for_project(
    conn: &Connection,
    project_id: &str,
    limit: u32,
) -> CoreResult<Vec<ActivityEvent>> {
    let mut stmt = conn.prepare(
        "SELECT id, workspace_id, project_id, entity_type, entity_id, event_type, payload_json, occurred_at
         FROM activity_events WHERE project_id = ?1 ORDER BY occurred_at DESC, id DESC LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![project_id, limit], |r| {
        Ok(ActivityEvent {
            id: r.get(0)?,
            workspace_id: r.get(1)?,
            project_id: r.get(2)?,
            entity_type: r.get(3)?,
            entity_id: r.get(4)?,
            event_type: r.get(5)?,
            payload_json: r.get(6)?,
            occurred_at: r.get(7)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
