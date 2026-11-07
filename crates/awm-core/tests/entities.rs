//! US-0103: every entity persists and loads back unchanged.
mod common;
use common::*;
use rusqlite::params;

#[test]
fn providers_are_seeded_with_the_seven_supported_choices() {
    let c = fresh();
    let mut stmt = c.prepare("SELECT id FROM providers ORDER BY id").unwrap();
    let ids: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(
        ids,
        [
            "chatgpt",
            "claude",
            "custom",
            "deepseek",
            "gemini",
            "grok",
            "perplexity"
        ]
    );
    let domains: String = c
        .query_row(
            "SELECT supported_domains FROM providers WHERE id='claude'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(domains, r#"["claude.ai"]"#);
}

#[test]
fn full_project_graph_round_trips() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Profile 3");
    c.execute("UPDATE ai_workspaces SET provider_account_label='work', plan_tier='free', chrome_profile_name='Work' WHERE id='w1'", []).unwrap();
    c.execute("UPDATE projects SET description='d', priority='high', current_phase='architecture', started_on='2026-11-01', target_on='2027-01-01' WHERE id='p1'", []).unwrap();
    sprint(&c, "sp1", "p1", 1, "active").unwrap();
    task(&c, "t1", "p1", Some("sp1")).unwrap();
    c.execute("UPDATE tasks SET description='x', priority='urgent', type='bug', due_on='2026-12-01', estimated_minutes=90, conversation_url='https://example.com/c/1' WHERE id='t1'", []).unwrap();
    c.execute(
        "INSERT INTO labels (id, project_id, name, color) VALUES ('l1','p1','backend','#7c8cff')",
        [],
    )
    .unwrap();
    c.execute(
        "INSERT INTO task_labels (task_id, label_id, project_id) VALUES ('t1','l1','p1')",
        [],
    )
    .unwrap();
    c.execute("INSERT INTO project_notes (id, project_id, kind, body_md, created_at, updated_at) VALUES ('n1','p1','decision','# Use SQLite',?1,?1)", [TS]).unwrap();
    c.execute("INSERT INTO git_repositories (id, project_id, local_path, remote_url, default_branch, created_at, updated_at) VALUES ('g1','p1','C:/code/p1','https://example.com/r.git','main',?1,?1)", [TS]).unwrap();

    let (label, plan, profile): (String, String, String) = c.query_row(
        "SELECT provider_account_label, plan_tier, chrome_profile_directory FROM ai_workspaces WHERE id='w1'", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).unwrap();
    assert_eq!(
        (label.as_str(), plan.as_str(), profile.as_str()),
        ("work", "free", "Profile 3")
    );

    let (phase, target): (String, String) = c
        .query_row(
            "SELECT current_phase, target_on FROM projects WHERE id='p1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(
        (phase.as_str(), target.as_str()),
        ("architecture", "2027-01-01")
    );

    let (prio, ty, est, url): (String, String, i64, String) = c
        .query_row(
            "SELECT priority, type, estimated_minutes, conversation_url FROM tasks WHERE id='t1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (prio.as_str(), ty.as_str(), est, url.as_str()),
        ("urgent", "bug", 90, "https://example.com/c/1")
    );

    let labels: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM task_labels WHERE task_id='t1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(labels, 1);
    let body: String = c
        .query_row("SELECT body_md FROM project_notes WHERE id='n1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(body, "# Use SQLite");
    let branch: String = c
        .query_row(
            "SELECT default_branch FROM git_repositories WHERE project_id='p1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(branch, "main");
}

#[test]
fn sessions_round_trip_with_summary_and_related_tasks() {
    let c = fresh();
    ws_with_active_project(&c, "w1", "p1", "Default");
    task(&c, "t1", "p1", None).unwrap();
    task(&c, "t2", "p1", None).unwrap();
    session(&c, "s1", "w1", "p1", Some("t1")).unwrap();
    c.execute("UPDATE work_sessions SET summary='did it', files_changed='a.rs', problems='none', next_action='ship', conversation_url='https://example.com/c/2' WHERE id='s1'", []).unwrap();
    stop_session(&c, "s1").unwrap();
    c.execute(
        "INSERT INTO session_tasks (session_id, task_id) VALUES ('s1','t1'), ('s1','t2')",
        [],
    )
    .unwrap();

    let (status, ended, reason, next): (String, String, String, String) = c
        .query_row(
            "SELECT status, ended_at, end_reason, next_action FROM work_sessions WHERE id='s1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .unwrap();
    assert_eq!(
        (
            status.as_str(),
            ended.as_str(),
            reason.as_str(),
            next.as_str()
        ),
        ("completed", LATER, "user", "ship")
    );
    let related: i64 = c
        .query_row(
            "SELECT COUNT(*) FROM session_tasks WHERE session_id='s1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(related, 2);
}

#[test]
fn quota_tables_round_trip() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    c.execute("INSERT INTO quota_events (id, workspace_id, status, detected_at, expected_reset_at, reset_kind, confidence, evidence_type, source, dedupe_key, created_at)
               VALUES ('e1','w1','limit_reached',?1,?2,'provider_explicit','high','provider_message','extension','k',?1)", params![TS, LATER]).unwrap();
    c.execute("INSERT INTO workspace_quota_state (workspace_id, status, since, expected_reset_at, reset_kind, last_event_id, monitoring_health, updated_at)
               VALUES ('w1','limit_reached',?1,?2,'provider_explicit','e1','connected',?1)", params![TS, LATER]).unwrap();
    c.execute("INSERT INTO quota_reset_rules (id, provider_id, duration_seconds, note) VALUES ('r1','claude',18000,'user configured')", []).unwrap();

    let (status, health): (String, String) = c.query_row(
        "SELECT status, monitoring_health FROM workspace_quota_state WHERE workspace_id='w1' AND window_label='default'", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    assert_eq!(
        (status.as_str(), health.as_str()),
        ("limit_reached", "connected")
    );
    let secs: i64 = c
        .query_row(
            "SELECT duration_seconds FROM quota_reset_rules WHERE provider_id='claude'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(secs, 18000);
    let reset: String = c
        .query_row(
            "SELECT expected_reset_at FROM quota_events WHERE id='e1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(reset, LATER);
}

#[test]
fn support_tables_round_trip() {
    let c = fresh();
    workspace(&c, "w1", "Default");
    c.execute("INSERT INTO extension_registrations (id, install_id, workspace_id, status, pairing_code_hash, extension_version, protocol_version, created_at)
               VALUES ('r1','install-1','w1','paired','hash','0.0.1',1,?1)", [TS]).unwrap();
    c.execute("INSERT INTO activity_events (id, workspace_id, entity_type, entity_id, event_type, payload_json, occurred_at)
               VALUES ('a1','w1','session','s1','session_started','{\"k\":1}',?1)", [TS]).unwrap();
    c.execute("INSERT INTO application_settings (key, value_json, updated_at) VALUES ('theme','\"dark\"',?1)", [TS]).unwrap();
    c.execute("INSERT INTO backup_history (id, trigger, status, started_at, finished_at, file_path, size_bytes, sha256, integrity_ok, app_schema_version)
               VALUES ('b1','scheduled','ok',?1,?2,'C:/b.db',1024,'abc',1,6)", params![TS, LATER]).unwrap();

    let trust: String = c
        .query_row(
            "SELECT trust FROM application_settings WHERE key='theme'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(trust, "local");
    let proto: i64 = c
        .query_row(
            "SELECT protocol_version FROM extension_registrations WHERE id='r1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(proto, 1);
    let ok: i64 = c
        .query_row(
            "SELECT integrity_ok FROM backup_history WHERE id='b1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(ok, 1);
    assert!(c.execute("INSERT INTO application_settings (key, value_json, updated_at) VALUES ('bad','not json',?1)", [TS]).is_err());
    assert!(c.execute("INSERT INTO activity_events (id, entity_type, event_type, payload_json, occurred_at) VALUES ('a2','x','y','{bad',?1)", [TS]).is_err());
}
