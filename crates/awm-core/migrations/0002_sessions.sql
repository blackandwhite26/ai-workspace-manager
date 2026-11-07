CREATE TABLE work_sessions (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  project_id TEXT NOT NULL,
  task_id TEXT,
  status TEXT NOT NULL DEFAULT 'running' CHECK (status IN ('running','completed')),
  started_at TEXT NOT NULL CHECK (started_at GLOB '????-??-??T??:??:??*Z'),
  ended_at TEXT CHECK (ended_at IS NULL OR ended_at GLOB '????-??-??T??:??:??*Z'),
  last_heartbeat_at TEXT NOT NULL CHECK (last_heartbeat_at GLOB '????-??-??T??:??:??*Z'),
  end_reason TEXT CHECK (end_reason IN ('user','recovered_keep','recovered_truncated','project_archived')),
  clock_anomaly INTEGER NOT NULL DEFAULT 0 CHECK (clock_anomaly IN (0,1)),
  conversation_url TEXT,
  summary TEXT, files_changed TEXT, problems TEXT, next_action TEXT,
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'),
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
