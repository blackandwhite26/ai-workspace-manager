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
  archived_at TEXT CHECK (archived_at IS NULL OR archived_at GLOB '????-??-??T??:??:??*Z'),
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
  deleted_at TEXT CHECK (deleted_at IS NULL OR deleted_at GLOB '????-??-??T??:??:??*Z'),
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'),
  updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z'),
  UNIQUE (id, workspace_id)
) STRICT;
CREATE UNIQUE INDEX ux_project_name ON projects(workspace_id, name COLLATE NOCASE) WHERE deleted_at IS NULL;
CREATE INDEX ix_projects_ws ON projects(workspace_id, status);

CREATE TABLE workspace_project_state (
  workspace_id TEXT PRIMARY KEY REFERENCES ai_workspaces(id),
  active_project_id TEXT,
  updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z'),
  FOREIGN KEY (active_project_id, workspace_id) REFERENCES projects(id, workspace_id)
) STRICT;

CREATE TABLE sprints (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL REFERENCES projects(id),
  sprint_number INTEGER NOT NULL CHECK (sprint_number > 0),
  name TEXT NOT NULL,
  goal TEXT,
  status TEXT NOT NULL DEFAULT 'planned' CHECK (status IN ('planned','active','completed','cancelled')),
  start_on TEXT CHECK (start_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'), end_on TEXT CHECK (end_on GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]'),
  retro_went_well TEXT, retro_went_wrong TEXT, retro_improve TEXT,
  completed_at TEXT CHECK (completed_at IS NULL OR completed_at GLOB '????-??-??T??:??:??*Z'),
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'), updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z'),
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
  completed_at TEXT CHECK (completed_at IS NULL OR completed_at GLOB '????-??-??T??:??:??*Z'),
  deleted_at TEXT CHECK (deleted_at IS NULL OR deleted_at GLOB '????-??-??T??:??:??*Z'),
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'), updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z'),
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
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'), updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z')
) STRICT;
CREATE INDEX ix_notes_project ON project_notes(project_id, updated_at DESC);

CREATE TABLE git_repositories (
  id TEXT PRIMARY KEY,
  project_id TEXT NOT NULL UNIQUE REFERENCES projects(id),
  local_path TEXT NOT NULL,
  remote_url TEXT, default_branch TEXT,
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'), updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z')
) STRICT;
