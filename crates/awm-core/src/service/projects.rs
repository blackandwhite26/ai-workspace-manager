use crate::clock::{parse_utc_ms, Clock};
use crate::domain::{Phase, Priority, ProjectStatus};
use crate::error::{CoreError, CoreResult};
use crate::ids::new_id;
use crate::repo::activity::{self, ActivityEvent, NewEvent};
use crate::repo::overview::{self, LastSession, SprintSummary, TaskStats};
use crate::repo::projects::{
    self, NewProject, Project, ProjectChanges, ProjectFilter, ProjectListItem,
};
use crate::repo::workspaces;
use crate::store::Store;
use crate::validation::{self, invalid_value, ValidationError};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateProjectInput {
    pub workspace_id: String,
    pub name: String,
    pub description: Option<String>,
    pub priority: Option<String>,
    pub current_phase: Option<String>,
    pub started_on: Option<String>,
    pub target_on: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectInput {
    pub name: String,
    pub description: Option<String>,
    pub priority: String,
    pub current_phase: Option<String>,
    pub started_on: Option<String>,
    pub target_on: Option<String>,
}

struct Checked {
    name: String,
    description: Option<String>,
    priority: Priority,
    phase: Option<Phase>,
    started_on: Option<String>,
    target_on: Option<String>,
}

fn check(
    name: &str,
    description: Option<&str>,
    priority: Option<&str>,
    phase: Option<&str>,
    started_on: Option<&str>,
    target_on: Option<&str>,
    default_phase: Option<Phase>,
) -> Result<Checked, ValidationError> {
    let priority = match priority.filter(|p| !p.is_empty()) {
        None => Priority::Medium,
        Some(p) => Priority::parse(p).ok_or_else(|| invalid_value("priority"))?,
    };
    let phase = match phase.filter(|p| !p.is_empty()) {
        None => default_phase,
        Some(p) => Some(Phase::parse(p).ok_or_else(|| invalid_value("phase"))?),
    };
    let started_on = validation::optional_date(started_on)?;
    let target_on = validation::optional_date(target_on)?;
    if let (Some(s), Some(t)) = (&started_on, &target_on) {
        if t < s {
            return Err(ValidationError {
                field: "target date",
                reason: "must not be before the start date",
            });
        }
    }
    Ok(Checked {
        name: validation::entity_name(name)?,
        description: validation::description(description)?,
        priority,
        phase,
        started_on,
        target_on,
    })
}

fn event(
    conn: &Connection,
    clock_now: &str,
    workspace_id: &str,
    project_id: &str,
    event_type: &str,
    payload: Option<&str>,
) -> CoreResult<()> {
    let id = new_id();
    activity::record(
        conn,
        &NewEvent {
            id: &id,
            workspace_id: Some(workspace_id),
            project_id: Some(project_id),
            entity_type: "project",
            entity_id: Some(project_id),
            event_type,
            payload_json: payload,
            at: clock_now,
        },
    )
}

fn require(conn: &Connection, id: &str) -> CoreResult<Project> {
    projects::get(conn, id)?.ok_or_else(|| CoreError::NotFound(format!("project {id}")))
}

fn name_conflict(
    conn: &Connection,
    workspace_id: &str,
    name: &str,
    except: Option<&str>,
) -> CoreResult<()> {
    if projects::name_taken(conn, workspace_id, name, except)? {
        let ws = workspaces::get(conn, workspace_id)?
            .map_or_else(|| "this workspace".to_owned(), |w| w.name);
        return Err(CoreError::Conflict(format!(
            "A project named '{name}' already exists in {ws}"
        )));
    }
    Ok(())
}

/// Creates a project. A workspace's first project becomes its active project automatically.
pub fn create(store: &Store, clock: &dyn Clock, input: CreateProjectInput) -> CoreResult<Project> {
    let c = check(
        &input.name,
        input.description.as_deref(),
        input.priority.as_deref(),
        input.current_phase.as_deref(),
        input.started_on.as_deref(),
        input.target_on.as_deref(),
        Some(Phase::Planning),
    )?;
    let now = clock.now();
    let id = new_id();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        let ws = workspaces::get(&tx, &input.workspace_id)?
            .ok_or_else(|| CoreError::NotFound(format!("workspace {}", input.workspace_id)))?;
        name_conflict(&tx, &ws.id, &c.name, None)?;
        projects::insert(
            &tx,
            &NewProject {
                id: &id,
                workspace_id: &ws.id,
                name: &c.name,
                description: c.description.as_deref(),
                priority: c.priority.as_str(),
                current_phase: c.phase.map(Phase::as_str),
                started_on: c.started_on.as_deref(),
                target_on: c.target_on.as_deref(),
                now: &now,
            },
        )?;
        event(&tx, &now, &ws.id, &id, "project_created", None)?;
        if projects::get_active(&tx, &ws.id)?.is_none() {
            projects::set_active(&tx, &ws.id, Some(&id), &now)?;
            event(
                &tx,
                &now,
                &ws.id,
                &id,
                "project_activated",
                Some("{\"automatic\":true}"),
            )?;
        }
        let saved = require(&tx, &id)?;
        tx.commit()?;
        Ok(saved)
    })
}

pub fn update(
    store: &Store,
    clock: &dyn Clock,
    id: &str,
    input: UpdateProjectInput,
) -> CoreResult<Project> {
    let c = check(
        &input.name,
        input.description.as_deref(),
        Some(&input.priority),
        input.current_phase.as_deref(),
        input.started_on.as_deref(),
        input.target_on.as_deref(),
        None,
    )?;
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        let existing = require(&tx, id)?;
        name_conflict(&tx, &existing.workspace_id, &c.name, Some(id))?;
        projects::update(
            &tx,
            id,
            &ProjectChanges {
                name: &c.name,
                description: c.description.as_deref(),
                priority: c.priority.as_str(),
                current_phase: c.phase.map(Phase::as_str),
                started_on: c.started_on.as_deref(),
                target_on: c.target_on.as_deref(),
            },
            &now,
        )?;
        event(
            &tx,
            &now,
            &existing.workspace_id,
            id,
            "project_updated",
            None,
        )?;
        let saved = require(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    })
}

/// Moves a project between active, paused, completed and archived.
pub fn set_status(store: &Store, clock: &dyn Clock, id: &str, status: &str) -> CoreResult<Project> {
    let to = ProjectStatus::parse(status).ok_or_else(|| invalid_value("status"))?;
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        let existing = require(&tx, id)?;
        if existing.status == to.as_str() {
            return Ok(existing);
        }
        // Archiving is refused by a database trigger while a session runs, and clears the active project.
        projects::set_status(&tx, id, to.as_str(), &now)?;
        let payload = format!(
            "{{\"from\":\"{}\",\"to\":\"{}\"}}",
            existing.status,
            to.as_str()
        );
        let kind = if to == ProjectStatus::Archived {
            "project_archived"
        } else {
            "project_status_changed"
        };
        event(&tx, &now, &existing.workspace_id, id, kind, Some(&payload))?;
        let saved = require(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    })
}

pub fn restore(store: &Store, clock: &dyn Clock, id: &str) -> CoreResult<Project> {
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        let existing = require(&tx, id)?;
        if existing.status != ProjectStatus::Archived.as_str() {
            return Err(CoreError::Conflict(
                "only archived projects can be restored".into(),
            ));
        }
        projects::set_status(&tx, id, ProjectStatus::Active.as_str(), &now)?;
        event(
            &tx,
            &now,
            &existing.workspace_id,
            id,
            "project_restored",
            None,
        )?;
        let saved = require(&tx, id)?;
        tx.commit()?;
        Ok(saved)
    })
}

/// Soft delete: the row and its history stay in the database. The UI asks for confirmation first.
pub fn delete(store: &Store, clock: &dyn Clock, id: &str) -> CoreResult<()> {
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        let existing = require(&tx, id)?;
        projects::soft_delete(&tx, id, &now)?;
        event(
            &tx,
            &now,
            &existing.workspace_id,
            id,
            "project_deleted",
            None,
        )?;
        tx.commit()?;
        Ok(())
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveProject {
    pub workspace_id: String,
    pub active_project_id: Option<String>,
}

/// Chooses the workspace's active project (or clears it with `None`).
/// Blocked while a session is running; archived projects cannot be activated.
pub fn set_active(
    store: &Store,
    clock: &dyn Clock,
    workspace_id: &str,
    project_id: Option<&str>,
) -> CoreResult<ActiveProject> {
    let now = clock.now();
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        workspaces::get(&tx, workspace_id)?
            .ok_or_else(|| CoreError::NotFound(format!("workspace {workspace_id}")))?;
        if let Some(pid) = project_id {
            let p = require(&tx, pid)?;
            if p.workspace_id != workspace_id {
                return Err(CoreError::Validation(ValidationError {
                    field: "project",
                    reason: "does not belong to this workspace",
                }));
            }
            if p.status == ProjectStatus::Archived.as_str() {
                return Err(CoreError::Conflict(
                    "Archived projects cannot be active. Restore the project first.".into(),
                ));
            }
        }
        let previous = projects::get_active(&tx, workspace_id)?;
        if previous.as_deref() != project_id {
            projects::set_active(&tx, workspace_id, project_id, &now)?;
            if let Some(pid) = project_id {
                event(&tx, &now, workspace_id, pid, "project_activated", None)?;
            } else if let Some(prev) = previous.as_deref() {
                event(&tx, &now, workspace_id, prev, "project_deactivated", None)?;
            }
        }
        tx.commit()?;
        Ok(ActiveProject {
            workspace_id: workspace_id.to_owned(),
            active_project_id: project_id.map(str::to_owned),
        })
    })
}

pub fn list(store: &Store, filter: &ProjectFilter) -> CoreResult<Vec<ProjectListItem>> {
    store.with_conn(|c| projects::list(c, filter))
}

pub fn get(store: &Store, id: &str) -> CoreResult<Project> {
    store.with_conn(|c| require(c, id))
}

/// Project history from the activity log, newest first.
pub fn history(store: &Store, project_id: &str, limit: u32) -> CoreResult<Vec<ActivityEvent>> {
    store.with_conn(|c| {
        require(c, project_id)?;
        activity::list_for_project(c, project_id, limit.clamp(1, 200))
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceRef {
    pub id: String,
    pub name: String,
    pub provider_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LastSessionInfo {
    #[serde(flatten)]
    pub session: LastSession,
    /// Derived from the stored instants, never from a counter.
    pub duration_seconds: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectOverview {
    pub project: Project,
    pub workspace: WorkspaceRef,
    pub is_active: bool,
    pub sprint: Option<SprintSummary>,
    pub tasks: TaskStats,
    pub next_action: Option<String>,
    pub last_session: Option<LastSessionInfo>,
    pub repository_path: Option<String>,
}

pub fn overview(store: &Store, id: &str) -> CoreResult<ProjectOverview> {
    store.with_conn(|conn| {
        let project = require(conn, id)?;
        let ws = workspaces::get(conn, &project.workspace_id)?
            .ok_or_else(|| CoreError::NotFound(format!("workspace {}", project.workspace_id)))?;
        let last = overview::last_session(conn, id)?.map(|session| {
            let start = parse_utc_ms(&session.started_at).unwrap_or(0);
            let end = parse_utc_ms(&session.ended_at).unwrap_or(start);
            LastSessionInfo {
                duration_seconds: ((end - start) / 1000).max(0),
                session,
            }
        });
        let next_action = last
            .as_ref()
            .and_then(|l| l.session.next_action.clone())
            .filter(|n| !n.trim().is_empty());
        Ok(ProjectOverview {
            is_active: projects::get_active(conn, &ws.id)?.as_deref() == Some(id),
            sprint: overview::active_sprint(conn, id)?,
            tasks: overview::task_stats(conn, id)?,
            repository_path: overview::repository_path(conn, id)?,
            workspace: WorkspaceRef {
                id: ws.id,
                name: ws.name,
                provider_id: ws.provider_id,
            },
            next_action,
            last_session: last,
            project,
        })
    })
}
