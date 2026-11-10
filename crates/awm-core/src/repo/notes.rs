use crate::error::CoreResult;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    pub project_id: String,
    pub kind: String,
    pub body_md: String,
    pub created_at: String,
    pub updated_at: String,
}

fn map(r: &Row<'_>) -> rusqlite::Result<Note> {
    Ok(Note {
        id: r.get(0)?,
        project_id: r.get(1)?,
        kind: r.get(2)?,
        body_md: r.get(3)?,
        created_at: r.get(4)?,
        updated_at: r.get(5)?,
    })
}

const COLUMNS: &str = "id, project_id, kind, body_md, created_at, updated_at";

pub fn list(conn: &Connection, project_id: &str) -> CoreResult<Vec<Note>> {
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM project_notes WHERE project_id = ?1 ORDER BY updated_at DESC, id DESC"))?;
    let rows = stmt.query_map([project_id], map)?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: &str) -> CoreResult<Option<Note>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM project_notes WHERE id = ?1"),
            [id],
            map,
        )
        .optional()?)
}

pub fn insert(
    conn: &Connection,
    id: &str,
    project_id: &str,
    kind: &str,
    body: &str,
    now: &str,
) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO project_notes (id, project_id, kind, body_md, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        params![id, project_id, kind, body, now],
    )?;
    Ok(())
}

pub fn update(conn: &Connection, id: &str, kind: &str, body: &str, now: &str) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE project_notes SET kind = ?2, body_md = ?3, updated_at = ?4 WHERE id = ?1",
        params![id, kind, body, now],
    )?)
}

pub fn delete(conn: &Connection, id: &str) -> CoreResult<usize> {
    Ok(conn.execute("DELETE FROM project_notes WHERE id = ?1", [id])?)
}
