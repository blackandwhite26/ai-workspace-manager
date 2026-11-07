CREATE TABLE activity_events (
  id TEXT PRIMARY KEY,
  workspace_id TEXT REFERENCES ai_workspaces(id),
  project_id TEXT REFERENCES projects(id),
  entity_type TEXT NOT NULL, entity_id TEXT,
  event_type TEXT NOT NULL,
  payload_json TEXT CHECK (payload_json IS NULL OR json_valid(payload_json)),
  occurred_at TEXT NOT NULL CHECK (occurred_at GLOB '????-??-??T??:??:??*Z')
) STRICT;
CREATE INDEX ix_activity ON activity_events(occurred_at DESC);

CREATE TABLE application_settings (
  key TEXT PRIMARY KEY,
  value_json TEXT NOT NULL CHECK (json_valid(value_json)),
  trust TEXT NOT NULL DEFAULT 'local' CHECK (trust IN ('local','imported_unconfirmed')),
  updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z')
) STRICT;

CREATE TABLE backup_history (
  id TEXT PRIMARY KEY,
  trigger TEXT NOT NULL CHECK (trigger IN ('scheduled','manual','pre_restore','pre_migration')),
  status TEXT NOT NULL CHECK (status IN ('started','ok','failed')),
  started_at TEXT NOT NULL CHECK (started_at GLOB '????-??-??T??:??:??*Z'), finished_at TEXT CHECK (finished_at IS NULL OR finished_at GLOB '????-??-??T??:??:??*Z'),
  file_path TEXT, size_bytes INTEGER, sha256 TEXT,
  integrity_ok INTEGER CHECK (integrity_ok IN (0,1)),
  app_schema_version INTEGER NOT NULL,
  error TEXT
) STRICT;
