use crate::error::CoreResult;
use rusqlite::{params, params_from_iter, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub description: Option<String>,
    pub status: String,
    pub priority: String,
    pub current_phase: Option<String>,
    pub started_on: Option<String>,
    pub target_on: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

/// A project with what the list needs to show it next to its workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectListItem {
    #[serde(flatten)]
    pub project: Project,
    pub workspace_name: String,
    pub provider_id: String,
    pub is_active: bool,
    pub open_tasks: i64,
}

const COLUMNS: &str =
    "p.id, p.workspace_id, p.name, p.description, p.status, p.priority, p.current_phase, \
                       p.started_on, p.target_on, p.created_at, p.updated_at";

fn map_project(r: &Row<'_>) -> rusqlite::Result<Project> {
    Ok(Project {
        id: r.get(0)?,
        workspace_id: r.get(1)?,
        name: r.get(2)?,
        description: r.get(3)?,
        status: r.get(4)?,
        priority: r.get(5)?,
        current_phase: r.get(6)?,
        started_on: r.get(7)?,
        target_on: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

#[derive(Debug, Default, Clone, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ProjectFilter {
    pub workspace_id: Option<String>,
    /// When absent, archived projects are hidden.
    pub status: Option<String>,
    pub search: Option<String>,
}

/// Lists non-deleted projects of non-archived workspaces.
pub fn list(conn: &Connection, filter: &ProjectFilter) -> CoreResult<Vec<ProjectListItem>> {
    let mut sql = format!(
        "SELECT {COLUMNS}, w.name, w.provider_id, COALESCE(s.active_project_id = p.id, 0),
                (SELECT COUNT(*) FROM tasks t WHERE t.project_id = p.id AND t.deleted_at IS NULL AND t.status <> 'done')
         FROM projects p
         JOIN ai_workspaces w ON w.id = p.workspace_id AND w.archived_at IS NULL
         LEFT JOIN workspace_project_state s ON s.workspace_id = p.workspace_id
         WHERE p.deleted_at IS NULL"
    );
    let mut args: Vec<String> = Vec::new();
    if let Some(ws) = &filter.workspace_id {
        args.push(ws.clone());
        sql.push_str(&format!(" AND p.workspace_id = ?{}", args.len()));
    }
    match &filter.status {
        Some(status) => {
            args.push(status.clone());
            sql.push_str(&format!(" AND p.status = ?{}", args.len()));
        }
        None => sql.push_str(" AND p.status <> 'archived'"),
    }
    if let Some(text) = filter
        .search
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        args.push(text.to_owned());
        sql.push_str(&format!(
            " AND instr(lower(p.name || ' ' || COALESCE(p.description, '')), lower(?{})) > 0",
            args.len()
        ));
    }
    sql.push_str(" ORDER BY w.created_at, w.name, p.name COLLATE NOCASE");

    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params_from_iter(args.iter()), |r| {
        Ok(ProjectListItem {
            project: map_project(r)?,
            workspace_name: r.get(11)?,
            provider_id: r.get(12)?,
            is_active: r.get::<_, i64>(13)? == 1,
            open_tasks: r.get(14)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn get(conn: &Connection, id: &str) -> CoreResult<Option<Project>> {
    Ok(conn
        .query_row(
            &format!("SELECT {COLUMNS} FROM projects p WHERE p.id = ?1 AND p.deleted_at IS NULL"),
            [id],
            map_project,
        )
        .optional()?)
}

pub struct NewProject<'a> {
    pub id: &'a str,
    pub workspace_id: &'a str,
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub priority: &'a str,
    pub current_phase: Option<&'a str>,
    pub started_on: Option<&'a str>,
    pub target_on: Option<&'a str>,
    pub now: &'a str,
}

pub fn insert(conn: &Connection, p: &NewProject<'_>) -> CoreResult<()> {
    conn.execute(
        "INSERT INTO projects (id, workspace_id, name, description, priority, current_phase, started_on, target_on, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?9)",
        params![p.id, p.workspace_id, p.name, p.description, p.priority, p.current_phase, p.started_on, p.target_on, p.now],
    )?;
    Ok(())
}

pub struct ProjectChanges<'a> {
    pub name: &'a str,
    pub description: Option<&'a str>,
    pub priority: &'a str,
    pub current_phase: Option<&'a str>,
    pub started_on: Option<&'a str>,
    pub target_on: Option<&'a str>,
}

pub fn update(conn: &Connection, id: &str, c: &ProjectChanges<'_>, now: &str) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE projects SET name = ?2, description = ?3, priority = ?4, current_phase = ?5, started_on = ?6, target_on = ?7, updated_at = ?8
         WHERE id = ?1 AND deleted_at IS NULL",
        params![id, c.name, c.description, c.priority, c.current_phase, c.started_on, c.target_on, now],
    )?)
}

pub fn set_status(conn: &Connection, id: &str, status: &str, now: &str) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE projects SET status = ?2, updated_at = ?3 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, status, now],
    )?)
}

pub fn soft_delete(conn: &Connection, id: &str, now: &str) -> CoreResult<usize> {
    Ok(conn.execute(
        "UPDATE projects SET deleted_at = ?2, updated_at = ?2 WHERE id = ?1 AND deleted_at IS NULL",
        params![id, now],
    )?)
}

/// Case-insensitive name check among a workspace's non-deleted projects.
pub fn name_taken(
    conn: &Connection,
    workspace_id: &str,
    name: &str,
    except_id: Option<&str>,
) -> CoreResult<bool> {
    let n: i64 = conn.query_row(
        "SELECT COUNT(*) FROM projects WHERE workspace_id = ?1 AND name = ?2 COLLATE NOCASE AND deleted_at IS NULL AND id <> COALESCE(?3, '')",
        params![workspace_id, name, except_id],
        |r| r.get(0),
    )?;
    Ok(n > 0)
}

pub fn get_active(conn: &Connection, workspace_id: &str) -> CoreResult<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT active_project_id FROM workspace_project_state WHERE workspace_id = ?1",
            [workspace_id],
            |r| r.get(0),
        )
        .optional()?
        .flatten())
}

pub fn set_active(
    conn: &Connection,
    workspace_id: &str,
    project_id: Option<&str>,
    now: &str,
) -> CoreResult<()> {
    conn.execute(
        "UPDATE workspace_project_state SET active_project_id = ?2, updated_at = ?3 WHERE workspace_id = ?1",
        params![workspace_id, project_id, now],
    )?;
    Ok(())
}
