# Database Design (v2)

Authoritative schema for the MVP. Implemented through versioned SQL migrations (`0001` to `0004`), each tested for up-migration on an empty database and on a populated fixture.

## 1. Conventions

| Topic | Decision |
|---|---|
| Instants | UTC ISO-8601 with `Z`, millisecond precision. GLOB CHECK on every `*_at` column |
| Date-only | `YYYY-MM-DD` (due, target, sprint dates) |
| Local days | Stats clip sessions to local-day boundaries at query time, using IANA zone and `week_start` from settings. Local times are never stored |
| IDs | UUIDv7 as TEXT, generated in Rust |
| Tables | `STRICT` |
| Pragmas | Per connection: `foreign_keys=ON`, `busy_timeout=5000`, `synchronous=NORMAL`. `journal_mode=WAL` is persistent. Set in connection init, not migrations |
| Writers | Desktop process only |
| Deletion | Soft delete (`deleted_at`) for projects and tasks. Hard delete is an explicit purge refused while sessions reference the row |
| Derived, not stored | Sprint completion %, task actual duration, current sprint, next action |
| Ordering | `sort_key` TEXT fractional index |
| Imports | Settings carry a `trust` flag |

Timestamp check (generate for every `*_at` column in migration tooling):

```sql
CHECK (created_at GLOB '????-??-??T??:??:??*Z')
```

## 2. Entity relationships

```text
providers 1─N ai_workspaces 1─1 workspace_project_state
ai_workspaces 1─N projects 1─N sprints
projects 1─N tasks (sprint optional, same project enforced)
projects 1─N labels ─ task_labels ─ tasks
projects 1─N project_notes
projects 1─0..1 git_repositories
ai_workspaces 1─N work_sessions ─ session_tasks ─ tasks
ai_workspaces 1─N quota_events ; ai_workspaces 1─N workspace_quota_state
ai_workspaces 1─0..1 extension_registrations
```

## 3. Migration 0001 — core

```sql
CREATE TABLE providers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  supported_domains TEXT NOT NULL DEFAULT '[]' CHECK (json_valid(supported_domains)),
  is_builtin INTEGER NOT NULL DEFAULT 0 CHECK (is_builtin IN (0,1))
) STRICT;

CREATE TABLE ai_workspaces (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 100),
  provider_id TEXT NOT NULL REFERENCES providers(id),
  provider_account_label TEXT,
  plan_tier TEXT,
  chrome_profile_directory TEXT NOT NULL
    CHECK (chrome_profile_directory IN ('Default','Guest Profile')
        OR (chrome_profile_directory GLOB 'Profile [0-9]*'
            AND chrome_profile_directory NOT GLOB '*[^A-Za-z0-9 ]*')),
  chrome_profile_name TEXT,
  is_enabled INTEGER NOT NULL DEFAULT 1 CHECK (is_enabled IN (0,1)),
  monitoring_enabled INTEGER NOT NULL DEFAULT 1 CHECK (monitoring_enabled IN (0,1)),
  archived_at TEXT,
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'),
  updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z')
) STRICT;
CREATE UNIQUE INDEX ux_ws_profile ON ai_workspaces(chrome_profile_directory) WHERE archived_at IS NULL;

CREATE TABLE projects (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  name TEXT NOT NULL CHECK (length(name) BETWEEN 1 AND 120),
  description TEXT,
  status TEXT NOT NULL DEFAULT 'active' CHECK (status IN ('active','paused','completed','archived')),
  priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low','medium','high','urgent')),
  current_phase TEXT CHECK (current_phase IN ('planning','research','architecture','development',
    'testing','bug_fixing','code_review','deployment','maintenance','completed')),
  started_on TEXT CHECK (started_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
  target_on TEXT CHECK (target_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
  deleted_at TEXT,
  created_at TEXT NOT NULL,
  updated_at TEXT NOT NULL,
  UNIQUE (id, workspace_id)
) STRICT;
CREATE UNIQUE INDEX ux_project_name ON projects(workspace_id, name COLLATE NOCASE) WHERE deleted_at IS NULL;
CREATE INDEX ix_projects_ws ON projects(workspace_id, status);

CREATE TABLE workspace_project_state (
  workspace_id TEXT PRIMARY KEY REFERENCES ai_workspaces(id),
  active_project_id TEXT,
  updated_at TEXT NOT NULL,
  FOREIGN KEY (active_project_id, workspace_id) REFERENCES projects(id, workspace_id)
) STRICT;

CREATE TABLE sprints (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  sprint_number INTEGER NOT NULL CHECK (sprint_number > 0),
  name TEXT NOT NULL,
  goal TEXT,
  status TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned','active','completed','cancelled')),
  start_on TEXT, end_on TEXT,
  retro_went_well TEXT, retro_went_wrong TEXT, retro_improve TEXT,
  completed_at TEXT,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
  CHECK (start_on IS NULL OR end_on IS NULL OR end_on >= start_on),
  CHECK (status <> 'active' OR start_on IS NOT NULL),
  UNIQUE (project_id, sprint_number),
  UNIQUE (id, project_id)
) STRICT;
CREATE UNIQUE INDEX ux_one_active_sprint ON sprints(project_id) WHERE status = 'active';

CREATE TABLE tasks (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  sprint_id TEXT,
  title TEXT NOT NULL CHECK (length(title) BETWEEN 1 AND 300),
  description TEXT,
  status TEXT NOT NULL DEFAULT 'todo' CHECK (status IN ('todo','in_progress','blocked','done')),
  priority TEXT NOT NULL DEFAULT 'medium' CHECK (priority IN ('low','medium','high','urgent')),
  type TEXT NOT NULL DEFAULT 'feature' CHECK (type IN ('feature','bug','improvement','research',
    'technical_debt','documentation','testing')),
  due_on TEXT CHECK (due_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
  estimated_minutes INTEGER CHECK (estimated_minutes IS NULL OR estimated_minutes >= 0),
  sort_key TEXT NOT NULL,
  conversation_url TEXT,
  completed_at TEXT,
  deleted_at TEXT,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL,
  CHECK ((status = 'done') = (completed_at IS NOT NULL)),
  FOREIGN KEY (sprint_id, project_id) REFERENCES sprints(id, project_id),
  UNIQUE (id, project_id)
) STRICT;
CREATE INDEX ix_tasks_project ON tasks(project_id, status, sort_key) WHERE deleted_at IS NULL;
CREATE INDEX ix_tasks_sprint ON tasks(sprint_id) WHERE deleted_at IS NULL;

CREATE TABLE labels (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  name TEXT NOT NULL, color TEXT,
  UNIQUE (project_id, name COLLATE NOCASE),
  UNIQUE (id, project_id)
) STRICT;
CREATE TABLE task_labels (
  task_id TEXT NOT NULL, label_id TEXT NOT NULL, project_id TEXT NOT NULL,
  PRIMARY KEY (task_id, label_id),
  FOREIGN KEY (task_id, project_id) REFERENCES tasks(id, project_id) ON DELETE CASCADE,
  FOREIGN KEY (label_id, project_id) REFERENCES labels(id, project_id) ON DELETE CASCADE
) STRICT;

CREATE TABLE project_notes (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  kind TEXT NOT NULL DEFAULT 'note' CHECK (kind IN ('note','decision','blocker','handoff','quick')),
  body_md TEXT NOT NULL,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL
) STRICT;
CREATE INDEX ix_notes_project ON project_notes(project_id, updated_at DESC);

CREATE TABLE git_repositories (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL UNIQUE REFERENCES projects(id),
  local_path TEXT NOT NULL,
  remote_url TEXT, default_branch TEXT,
  created_at TEXT NOT NULL, updated_at TEXT NOT NULL
) STRICT;
```

## 4. Migration 0002 — sessions

```sql
CREATE TABLE work_sessions (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  project_id TEXT NOT NULL,
  task_id TEXT,
  status TEXT NOT NULL DEFAULT 'running' CHECK (status IN ('running','completed')),
  started_at TEXT NOT NULL CHECK (started_at GLOB '????-??-??T??:??:??*Z'),
  ended_at TEXT CHECK (ended_at IS NULL OR ended_at GLOB '????-??-??T??:??:??*Z'),
  last_heartbeat_at TEXT NOT NULL,
  end_reason TEXT CHECK (end_reason IN ('user','recovered_keep','recovered_truncated','project_archived')),
  clock_anomaly INTEGER NOT NULL DEFAULT 0 CHECK (clock_anomaly IN (0,1)),
  conversation_url TEXT,
  summary TEXT, files_changed TEXT, problems TEXT, next_action TEXT,
  created_at TEXT NOT NULL,
  CHECK ((status = 'running') = (ended_at IS NULL)),
  CHECK (ended_at IS NULL OR ended_at >= started_at),
  FOREIGN KEY (project_id, workspace_id) REFERENCES projects(id, workspace_id),
  FOREIGN KEY (task_id, project_id) REFERENCES tasks(id, project_id)
) STRICT;
CREATE UNIQUE INDEX ux_one_running_session ON work_sessions(workspace_id) WHERE status = 'running';
CREATE INDEX ix_sessions_hist ON work_sessions(workspace_id, started_at DESC);
CREATE INDEX ix_sessions_project ON work_sessions(project_id, started_at DESC);

CREATE TABLE session_tasks (
  session_id TEXT NOT NULL REFERENCES work_sessions(id) ON DELETE CASCADE,
  task_id TEXT NOT NULL REFERENCES tasks(id),
  PRIMARY KEY (session_id, task_id)
) STRICT;

CREATE TRIGGER trg_session_needs_active_project BEFORE INSERT ON work_sessions
WHEN NOT EXISTS (SELECT 1 FROM workspace_project_state s
                 WHERE s.workspace_id = NEW.workspace_id AND s.active_project_id = NEW.project_id)
BEGIN SELECT RAISE(ABORT, 'project is not active for this workspace'); END;

CREATE TRIGGER trg_no_switch_while_running BEFORE UPDATE OF active_project_id ON workspace_project_state
WHEN OLD.active_project_id IS NOT NULL AND NEW.active_project_id IS NOT OLD.active_project_id
 AND EXISTS (SELECT 1 FROM work_sessions w WHERE w.workspace_id = OLD.workspace_id AND w.status = 'running')
BEGIN SELECT RAISE(ABORT, 'stop the running session before switching project'); END;

CREATE TRIGGER trg_no_archive_while_running BEFORE UPDATE OF status, deleted_at ON projects
WHEN (NEW.status = 'archived' OR NEW.deleted_at IS NOT NULL)
 AND EXISTS (SELECT 1 FROM work_sessions w WHERE w.project_id = NEW.id AND w.status = 'running')
BEGIN SELECT RAISE(ABORT, 'project has a running session'); END;

CREATE TRIGGER trg_clear_active_on_archive AFTER UPDATE OF status, deleted_at ON projects
WHEN NEW.status = 'archived' OR NEW.deleted_at IS NOT NULL
BEGIN UPDATE workspace_project_state SET active_project_id = NULL WHERE active_project_id = NEW.id; END;
```

`updated_at` trigger pattern (generate one per table):

```sql
CREATE TRIGGER trg_tasks_touch AFTER UPDATE ON tasks
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE tasks SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;
```

## 5. Migration 0003 — quota and extension

```sql
CREATE TABLE quota_events (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  window_label TEXT NOT NULL DEFAULT 'default',
  status TEXT NOT NULL CHECK (status IN ('available','limit_reached','reset_pending','unknown','monitoring_unavailable')),
  detected_at TEXT NOT NULL,
  expected_reset_at TEXT,
  reset_kind TEXT NOT NULL DEFAULT 'unknown' CHECK (reset_kind IN ('provider_explicit','configured_rule','manual','unknown')),
  actual_available_at TEXT,
  confidence TEXT CHECK (confidence IN ('high','medium','low')),
  evidence_type TEXT CHECK (evidence_type IN ('provider_message','provider_timestamp','manual')),
  source TEXT NOT NULL CHECK (source IN ('extension','manual','system')),
  dedupe_key TEXT,
  supersedes_event_id TEXT REFERENCES quota_events(id),
  created_at TEXT NOT NULL,
  CHECK (expected_reset_at IS NULL OR reset_kind <> 'unknown')
) STRICT;
CREATE UNIQUE INDEX ux_quota_dedupe ON quota_events(workspace_id, dedupe_key) WHERE dedupe_key IS NOT NULL;
CREATE INDEX ix_quota_ws ON quota_events(workspace_id, detected_at DESC);

CREATE TABLE workspace_quota_state (
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  window_label TEXT NOT NULL DEFAULT 'default',
  status TEXT NOT NULL, since TEXT NOT NULL,
  expected_reset_at TEXT, reset_kind TEXT NOT NULL DEFAULT 'unknown',
  last_event_id TEXT REFERENCES quota_events(id),
  monitoring_health TEXT NOT NULL DEFAULT 'never_connected'
    CHECK (monitoring_health IN ('connected','disconnected','never_connected','disabled')),
  last_seen_at TEXT, updated_at TEXT NOT NULL,
  PRIMARY KEY (workspace_id, window_label)
) STRICT;

CREATE TABLE quota_reset_rules (
  id TEXT PRIMARY KEY,
  provider_id TEXT NOT NULL REFERENCES providers(id),
  window_label TEXT NOT NULL DEFAULT 'default',
  duration_seconds INTEGER NOT NULL CHECK (duration_seconds > 0),
  note TEXT,
  UNIQUE (provider_id, window_label)
) STRICT;

CREATE TABLE extension_registrations (
  id TEXT PRIMARY KEY,
  install_id TEXT NOT NULL UNIQUE,
  workspace_id TEXT UNIQUE REFERENCES ai_workspaces(id),
  status TEXT NOT NULL DEFAULT 'pending' CHECK (status IN ('pending','paired','revoked')),
  pairing_code_hash TEXT,
  pairing_expires_at TEXT,
  extension_version TEXT, protocol_version INTEGER,
  paired_at TEXT, last_seen_at TEXT,
  created_at TEXT NOT NULL
) STRICT;
```

`quota_reset_rules` is never seeded: no universal reset interval exists.

## 6. Migration 0004 — support

```sql
CREATE TABLE activity_events (
  id TEXT PRIMARY KEY,
  workspace_id TEXT REFERENCES ai_workspaces(id),
  project_id TEXT REFERENCES projects(id),
  entity_type TEXT NOT NULL, entity_id TEXT,
  event_type TEXT NOT NULL,
  payload_json TEXT CHECK (payload_json IS NULL OR json_valid(payload_json)),
  occurred_at TEXT NOT NULL
) STRICT;
CREATE INDEX ix_activity ON activity_events(occurred_at DESC);

CREATE TABLE application_settings (
  key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL CHECK (json_valid(value_json)),
  trust TEXT NOT NULL DEFAULT 'local' CHECK (trust IN ('local','imported_unconfirmed')),
  updated_at TEXT NOT NULL
) STRICT;

CREATE TABLE backup_history (
  id TEXT PRIMARY KEY,
  trigger TEXT NOT NULL CHECK (trigger IN ('scheduled','manual','pre_restore','pre_migration')),
  status TEXT NOT NULL CHECK (status IN ('started','ok','failed')),
  started_at TEXT NOT NULL, finished_at TEXT,
  file_path TEXT, size_bytes INTEGER, sha256 TEXT,
  integrity_ok INTEGER CHECK (integrity_ok IN (0,1)),
  app_schema_version INTEGER NOT NULL,
  error TEXT
) STRICT;
```

## 7. Rules the schema cannot express

| Rule | Enforced where | Test |
|---|---|---|
| Completing a sprint never marks tasks done | Domain service | Domain test with carry-over |
| Tasks leave a cancelled or deleted sprint to the backlog | Domain service | Integration |
| Stats clip sessions at local midnight across DST | Stats module | Spring-forward and fall-back fixtures |
| Overlaps reported per workspace, aggregate separate | Stats module | Unit |
| Backup via Online Backup API then `integrity_check` | Backup service | Corrupt-file test |
| Newer-schema restore refused | Restore service | Version-mismatch test |
| `activity_events` retention (180 days default) | Scheduled job | Unit |
| Path-bearing imported settings need confirmation | Import service | Untrusted-import test |

## 8. Notes

- If multiple Chrome user-data directories are ever supported, make the unique index on `(chrome_user_data_dir, chrome_profile_directory)`.
- Hard-deleting a task or project is a purge that is refused when sessions reference it, which is why session foreign keys do not use `ON DELETE SET NULL`.
- Failed migrations: take a `pre_migration` backup, run in a transaction, roll back on error, surface a clear recovery message.
