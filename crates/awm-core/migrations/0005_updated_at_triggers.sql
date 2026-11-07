CREATE TRIGGER trg_ai_workspaces_touch AFTER UPDATE ON ai_workspaces
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE ai_workspaces SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_projects_touch AFTER UPDATE ON projects
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE projects SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_workspace_project_state_touch AFTER UPDATE ON workspace_project_state
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE workspace_project_state SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE workspace_id = NEW.workspace_id; END;

CREATE TRIGGER trg_sprints_touch AFTER UPDATE ON sprints
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE sprints SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_tasks_touch AFTER UPDATE ON tasks
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE tasks SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_project_notes_touch AFTER UPDATE ON project_notes
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE project_notes SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_git_repositories_touch AFTER UPDATE ON git_repositories
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE git_repositories SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE id = NEW.id; END;

CREATE TRIGGER trg_application_settings_touch AFTER UPDATE ON application_settings
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE application_settings SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now') WHERE key = NEW.key; END;

CREATE TRIGGER trg_workspace_quota_state_touch AFTER UPDATE ON workspace_quota_state
WHEN NEW.updated_at = OLD.updated_at
BEGIN UPDATE workspace_quota_state SET updated_at = strftime('%Y-%m-%dT%H:%M:%fZ','now')
  WHERE workspace_id = NEW.workspace_id AND window_label = NEW.window_label; END;
