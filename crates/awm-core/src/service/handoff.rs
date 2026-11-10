//! A plain-text summary a person can paste into a new AI conversation. Templated, no AI, no network.
use crate::error::CoreResult;
use crate::repo::{notes, overview, providers};
use crate::service::projects::{self, ProjectOverview};
use crate::store::Store;

const MAX_OPEN_TASKS: u32 = 15;
const MAX_LIST_NOTES: usize = 5;
const MAX_HANDOFF_CHARS: usize = 1500;

fn words(s: &str) -> String {
    s.replace('_', " ")
}

fn first_line(s: &str) -> &str {
    s.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
}

fn duration(seconds: i64) -> String {
    match seconds {
        s if s < 60 => "under a minute".to_owned(),
        s if s < 3600 => format!("{}m", s / 60),
        s => format!("{}h {}m", s / 3600, (s % 3600) / 60),
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(max).collect::<String>())
    }
}

pub fn render(
    o: &ProjectOverview,
    provider_name: &str,
    open_tasks: &[overview::OpenTask],
    notes: &[notes::Note],
) -> String {
    let p = &o.project;
    let mut out = format!("# Project handoff: {}\n", p.name);
    out.push_str(&format!(
        "Workspace: {} | Provider: {provider_name}\n",
        o.workspace.name
    ));
    out.push_str(&format!(
        "Status: {} | Phase: {} | Priority: {}\n",
        words(&p.status),
        p.current_phase
            .as_deref()
            .map_or("not set".to_owned(), words),
        p.priority
    ));
    if let Some(d) = p.description.as_deref() {
        out.push_str(&format!("\n{d}\n"));
    }
    if let Some(s) = &o.sprint {
        out.push_str(&format!(
            "\nSprint: {} ({}/{} tasks done, {}%)",
            s.name, s.done_tasks, s.total_tasks, s.completion_percent
        ));
        if let Some(g) = s.goal.as_deref() {
            out.push_str(&format!(". Goal: {g}"));
        }
        out.push('\n');
    }
    if let Some(l) = &o.last_session {
        out.push_str(&format!(
            "\nLast session: {} ({})",
            &l.session.ended_at[..10],
            duration(l.duration_seconds)
        ));
        if let Some(s) = l
            .session
            .summary
            .as_deref()
            .filter(|s| !s.trim().is_empty())
        {
            out.push_str(&format!(": {}", s.trim()));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "Next action: {}\n",
        o.next_action.as_deref().unwrap_or("not set")
    ));
    if let Some(path) = &o.repository_path {
        out.push_str(&format!("Repository: {path}\n"));
    }

    out.push_str(&format!("\n## Open tasks ({})\n", o.tasks.open));
    if open_tasks.is_empty() {
        out.push_str("None\n");
    }
    for t in open_tasks {
        out.push_str(&format!(
            "- [{}] ({}) {}\n",
            words(&t.status),
            t.priority,
            t.title
        ));
    }
    if o.tasks.open > i64::from(MAX_OPEN_TASKS) {
        out.push_str(&format!(
            "- … and {} more\n",
            o.tasks.open - i64::from(MAX_OPEN_TASKS)
        ));
    }

    for (heading, kind) in [("Blockers", "blocker"), ("Decisions", "decision")] {
        let items: Vec<_> = notes
            .iter()
            .filter(|n| n.kind == kind)
            .take(MAX_LIST_NOTES)
            .collect();
        if !items.is_empty() {
            out.push_str(&format!("\n## {heading}\n"));
            for n in items {
                out.push_str(&format!("- {}\n", truncate(first_line(&n.body_md), 200)));
            }
        }
    }
    if let Some(h) = notes.iter().find(|n| n.kind == "handoff") {
        out.push_str(&format!(
            "\n## Handoff note\n{}\n",
            truncate(h.body_md.trim(), MAX_HANDOFF_CHARS)
        ));
    }
    out
}

pub fn handoff_context(store: &Store, project_id: &str) -> CoreResult<String> {
    let o = projects::overview(store, project_id)?;
    store.with_conn(|conn| {
        let provider_name = providers::list(conn)?
            .into_iter()
            .find(|p| p.id == o.workspace.provider_id)
            .map_or_else(|| o.workspace.provider_id.clone(), |p| p.name);
        let tasks = overview::open_tasks(conn, project_id, MAX_OPEN_TASKS)?;
        let notes = notes::list(conn, project_id)?;
        Ok(render(&o, &provider_name, &tasks, &notes))
    })
}
