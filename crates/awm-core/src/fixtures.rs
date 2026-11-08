//! Development sample data: six workspaces with projects, sprints, tasks and sessions.
//! Never called in release builds; the desktop app only calls it in debug builds when `AWM_SEED_DEV=1`.
//! Everything is inserted through the real schema, so the data also proves the constraints hold.
use crate::clock::Clock;
use crate::error::{CoreError, CoreResult};
use crate::ids::new_id;
use crate::store::Store;
use rusqlite::{params, Transaction};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct SeedReport {
    pub workspaces: usize,
    pub projects: usize,
    pub sprints: usize,
    pub tasks: usize,
    pub sessions: usize,
}

struct WorkspaceSeed {
    provider: &'static str,
    name: &'static str,
    profile: &'static str,
    projects: &'static [&'static str],
}

const WORKSPACES: [WorkspaceSeed; 6] = [
    WorkspaceSeed {
        provider: "claude",
        name: "Claude (personal)",
        profile: "Default",
        projects: &["SaaS Boilerplate", "Folya API"],
    },
    WorkspaceSeed {
        provider: "chatgpt",
        name: "ChatGPT (work)",
        profile: "Profile 1",
        projects: &["ProjectDock"],
    },
    WorkspaceSeed {
        provider: "deepseek",
        name: "DeepSeek",
        profile: "Profile 2",
        projects: &["TabNest"],
    },
    WorkspaceSeed {
        provider: "grok",
        name: "Grok",
        profile: "Profile 3",
        projects: &["Side Experiments"],
    },
    WorkspaceSeed {
        provider: "gemini",
        name: "Gemini",
        profile: "Profile 4",
        projects: &["Docs Rewrite"],
    },
    WorkspaceSeed {
        provider: "perplexity",
        name: "Perplexity",
        profile: "Profile 5",
        projects: &["Research Notes"],
    },
];

// (title, status, priority, type, minutes)
const TASKS: [(&str, &str, &str, &str, i64); 5] = [
    ("Set up project structure", "done", "high", "feature", 120),
    ("Design the data model", "done", "high", "research", 90),
    (
        "Implement the core flow",
        "in_progress",
        "urgent",
        "feature",
        240,
    ),
    ("Fix flaky startup", "blocked", "medium", "bug", 60),
    ("Write the README", "todo", "low", "documentation", 45),
];

const HOUR_MS: i64 = 3_600_000;

/// Refuses to run when workspaces already exist, so real data is never mixed with samples.
pub fn seed_dev(store: &Store, clock: &dyn Clock) -> CoreResult<SeedReport> {
    store.with_conn(|conn| {
        let existing: i64 =
            conn.query_row("SELECT COUNT(*) FROM ai_workspaces", [], |r| r.get(0))?;
        if existing > 0 {
            return Err(CoreError::Conflict(
                "the database already contains workspaces".into(),
            ));
        }
        let tx = conn.transaction()?;
        let report = seed(&tx, clock)?;
        tx.commit()?;
        Ok(report)
    })
}

fn seed(tx: &Transaction<'_>, clock: &dyn Clock) -> CoreResult<SeedReport> {
    let now_ms = clock.now_ms();
    let at = |offset_ms: i64| crate::clock::format_utc_ms(now_ms + offset_ms);
    let now = at(0);
    let mut report = SeedReport::default();

    for (w_index, w) in WORKSPACES.iter().enumerate() {
        let ws_id = new_id();
        tx.execute(
            "INSERT INTO ai_workspaces (id, name, provider_id, provider_account_label, plan_tier, chrome_profile_directory, chrome_profile_name, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'free', ?5, ?6, ?7, ?7)",
            params![ws_id, w.name, w.provider, format!("account {}", w_index + 1), w.profile, format!("Profile {}", w_index + 1), now],
        )?;
        tx.execute("INSERT INTO workspace_project_state (workspace_id, active_project_id, updated_at) VALUES (?1, NULL, ?2)", params![ws_id, now])?;
        report.workspaces += 1;

        let mut first_project: Option<String> = None;
        for (p_index, project_name) in w.projects.iter().enumerate() {
            let project_id = new_id();
            tx.execute(
                "INSERT INTO projects (id, workspace_id, name, description, priority, current_phase, started_on, created_at, updated_at)
                 VALUES (?1, ?2, ?3, 'Sample project for development', 'medium', 'development', '2026-11-02', ?4, ?4)",
                params![project_id, ws_id, project_name, now],
            )?;
            report.projects += 1;
            if p_index == 0 {
                first_project = Some(project_id.clone());
            }

            let sprint_id = new_id();
            tx.execute(
                "INSERT INTO sprints (id, project_id, sprint_number, name, goal, status, start_on, end_on, created_at, updated_at)
                 VALUES (?1, ?2, 1, 'Sprint 1', 'Ship the first slice', 'active', '2026-11-02', '2026-11-13', ?3, ?3)",
                params![sprint_id, project_id, now],
            )?;
            report.sprints += 1;

            for (t_index, (title, status, priority, kind, minutes)) in TASKS.iter().enumerate() {
                let completed = if *status == "done" {
                    Some(at(-HOUR_MS * 24))
                } else {
                    None
                };
                tx.execute(
                    "INSERT INTO tasks (id, project_id, sprint_id, title, status, priority, type, estimated_minutes, sort_key, completed_at, created_at, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?11)",
                    params![new_id(), project_id, sprint_id, title, status, priority, kind, minutes, format!("a{t_index:03}"), completed, now],
                )?;
                report.tasks += 1;
            }
        }

        // Active project first, then history: one finished session yesterday.
        let active = first_project.expect("every workspace has a project");
        tx.execute(
            "UPDATE workspace_project_state SET active_project_id = ?2 WHERE workspace_id = ?1",
            params![ws_id, active],
        )?;
        tx.execute(
            "INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, ended_at, last_heartbeat_at, end_reason, summary, next_action, created_at)
             VALUES (?1, ?2, ?3, 'completed', ?4, ?5, ?5, 'user', 'Sketched the data model and the first screens.', 'Implement the core flow', ?4)",
            params![new_id(), ws_id, active, at(-HOUR_MS * 26), at(-HOUR_MS * 24)],
        )?;
        report.sessions += 1;

        // The first workspace has a session running right now and an exhausted quota.
        if w_index == 0 {
            tx.execute(
                "INSERT INTO work_sessions (id, workspace_id, project_id, status, started_at, last_heartbeat_at, created_at)
                 VALUES (?1, ?2, ?3, 'running', ?4, ?5, ?4)",
                params![new_id(), ws_id, active, at(-HOUR_MS / 2), now],
            )?;
            report.sessions += 1;

            let event_id = new_id();
            tx.execute(
                "INSERT INTO quota_events (id, workspace_id, status, detected_at, expected_reset_at, reset_kind, source, created_at)
                 VALUES (?1, ?2, 'limit_reached', ?3, ?4, 'manual', 'manual', ?3)",
                params![event_id, ws_id, at(-HOUR_MS), at(HOUR_MS * 3)],
            )?;
            tx.execute(
                "INSERT INTO workspace_quota_state (workspace_id, status, since, expected_reset_at, reset_kind, last_event_id, updated_at)
                 VALUES (?1, 'limit_reached', ?2, ?3, 'manual', ?4, ?2)",
                params![ws_id, at(-HOUR_MS), at(HOUR_MS * 3), event_id],
            )?;
        } else {
            tx.execute(
                "INSERT INTO workspace_quota_state (workspace_id, status, since, updated_at) VALUES (?1, 'available', ?2, ?2)",
                params![ws_id, now],
            )?;
        }
    }
    Ok(report)
}

/// Deletes all workspace data (providers, settings and backup history stay). For tests and dev resets.
pub fn clear_all(store: &Store) -> CoreResult<()> {
    store.with_conn(|conn| {
        let tx = conn.transaction()?;
        for table in [
            "task_labels",
            "session_tasks",
            "work_sessions",
            "tasks",
            "labels",
            "sprints",
            "project_notes",
            "git_repositories",
            "workspace_project_state",
            "projects",
            "workspace_quota_state",
            "quota_events",
            "quota_reset_rules",
            "extension_registrations",
            "activity_events",
            "ai_workspaces",
        ] {
            tx.execute(&format!("DELETE FROM {table}"), [])?;
        }
        tx.commit()?;
        Ok(())
    })
}
