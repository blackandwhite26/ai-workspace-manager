//! Read-only queries behind the project overview and the handoff context.
use crate::error::CoreResult;
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskStats {
    pub todo: i64,
    pub in_progress: i64,
    pub blocked: i64,
    pub done: i64,
    pub total: i64,
    /// Everything that is not done.
    pub open: i64,
}

pub fn task_stats(conn: &Connection, project_id: &str) -> CoreResult<TaskStats> {
    let mut stats = TaskStats::default();
    let mut stmt = conn.prepare("SELECT status, COUNT(*) FROM tasks WHERE project_id = ?1 AND deleted_at IS NULL GROUP BY status")?;
    let rows = stmt.query_map([project_id], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
    })?;
    for row in rows {
        let (status, n) = row?;
        match status.as_str() {
            "todo" => stats.todo = n,
            "in_progress" => stats.in_progress = n,
            "blocked" => stats.blocked = n,
            "done" => stats.done = n,
            _ => {}
        }
    }
    stats.total = stats.todo + stats.in_progress + stats.blocked + stats.done;
    stats.open = stats.total - stats.done;
    Ok(stats)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SprintSummary {
    pub id: String,
    pub number: i64,
    pub name: String,
    pub goal: Option<String>,
    pub start_on: Option<String>,
    pub end_on: Option<String>,
    pub total_tasks: i64,
    pub done_tasks: i64,
    /// done / total, 0 for an empty sprint. Never divides by zero.
    pub completion_percent: u32,
}

pub fn active_sprint(conn: &Connection, project_id: &str) -> CoreResult<Option<SprintSummary>> {
    let row = conn
        .query_row(
            "SELECT s.id, s.sprint_number, s.name, s.goal, s.start_on, s.end_on,
                    (SELECT COUNT(*) FROM tasks t WHERE t.sprint_id = s.id AND t.deleted_at IS NULL),
                    (SELECT COUNT(*) FROM tasks t WHERE t.sprint_id = s.id AND t.deleted_at IS NULL AND t.status = 'done')
             FROM sprints s WHERE s.project_id = ?1 AND s.status = 'active'",
            [project_id],
            |r| {
                Ok(SprintSummary {
                    id: r.get(0)?,
                    number: r.get(1)?,
                    name: r.get(2)?,
                    goal: r.get(3)?,
                    start_on: r.get(4)?,
                    end_on: r.get(5)?,
                    total_tasks: r.get(6)?,
                    done_tasks: r.get(7)?,
                    completion_percent: 0,
                })
            },
        )
        .optional()?;
    Ok(row.map(|mut s| {
        s.completion_percent = if s.total_tasks == 0 {
            0
        } else {
            ((s.done_tasks as f64 / s.total_tasks as f64) * 100.0).round() as u32
        };
        s
    }))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastSession {
    pub started_at: String,
    pub ended_at: String,
    pub summary: Option<String>,
    pub next_action: Option<String>,
}

pub fn last_session(conn: &Connection, project_id: &str) -> CoreResult<Option<LastSession>> {
    Ok(conn
        .query_row(
            "SELECT started_at, ended_at, summary, next_action FROM work_sessions
             WHERE project_id = ?1 AND status = 'completed' ORDER BY ended_at DESC, id DESC LIMIT 1",
            [project_id],
            |r| Ok(LastSession { started_at: r.get(0)?, ended_at: r.get(1)?, summary: r.get(2)?, next_action: r.get(3)? }),
        )
        .optional()?)
}

pub fn repository_path(conn: &Connection, project_id: &str) -> CoreResult<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT local_path FROM git_repositories WHERE project_id = ?1",
            [project_id],
            |r| r.get(0),
        )
        .optional()?)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenTask {
    pub id: String,
    pub title: String,
    pub status: String,
    pub priority: String,
}

/// Not-done tasks: in progress first, then blocked, then todo; most urgent first within each.
pub fn open_tasks(conn: &Connection, project_id: &str, limit: u32) -> CoreResult<Vec<OpenTask>> {
    let mut stmt = conn.prepare(
        "SELECT id, title, status, priority FROM tasks WHERE project_id = ?1 AND deleted_at IS NULL AND status <> 'done'
         ORDER BY CASE status WHEN 'in_progress' THEN 0 WHEN 'blocked' THEN 1 ELSE 2 END,
                  CASE priority WHEN 'urgent' THEN 0 WHEN 'high' THEN 1 WHEN 'medium' THEN 2 ELSE 3 END,
                  sort_key, id
         LIMIT ?2",
    )?;
    let rows = stmt.query_map(params![project_id, limit], |r| {
        Ok(OpenTask {
            id: r.get(0)?,
            title: r.get(1)?,
            status: r.get(2)?,
            priority: r.get(3)?,
        })
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}
