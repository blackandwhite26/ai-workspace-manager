CREATE TABLE quota_events (
  id TEXT PRIMARY KEY,
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  window_label TEXT NOT NULL DEFAULT 'default',
  status TEXT NOT NULL CHECK (status IN ('available','limit_reached','reset_pending','unknown','monitoring_unavailable')),
  detected_at TEXT NOT NULL CHECK (detected_at GLOB '????-??-??T??:??:??*Z'),
  expected_reset_at TEXT CHECK (expected_reset_at IS NULL OR expected_reset_at GLOB '????-??-??T??:??:??*Z'),
  reset_kind TEXT NOT NULL DEFAULT 'unknown' CHECK (reset_kind IN ('provider_explicit','configured_rule','manual','unknown')),
  actual_available_at TEXT CHECK (actual_available_at IS NULL OR actual_available_at GLOB '????-??-??T??:??:??*Z'),
  confidence TEXT CHECK (confidence IN ('high','medium','low')),
  evidence_type TEXT CHECK (evidence_type IN ('provider_message','provider_timestamp','manual')),
  source TEXT NOT NULL CHECK (source IN ('extension','manual','system')),
  dedupe_key TEXT,
  supersedes_event_id TEXT REFERENCES quota_events(id),
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z'),
  CHECK (expected_reset_at IS NULL OR reset_kind <> 'unknown')
) STRICT;
CREATE UNIQUE INDEX ux_quota_dedupe ON quota_events(workspace_id, dedupe_key) WHERE dedupe_key IS NOT NULL;
CREATE INDEX ix_quota_ws ON quota_events(workspace_id, detected_at DESC);

CREATE TABLE workspace_quota_state (
  workspace_id TEXT NOT NULL REFERENCES ai_workspaces(id),
  window_label TEXT NOT NULL DEFAULT 'default',
  status TEXT NOT NULL, since TEXT NOT NULL,
  expected_reset_at TEXT CHECK (expected_reset_at IS NULL OR expected_reset_at GLOB '????-??-??T??:??:??*Z'), reset_kind TEXT NOT NULL DEFAULT 'unknown',
  last_event_id TEXT REFERENCES quota_events(id),
  monitoring_health TEXT NOT NULL DEFAULT 'never_connected'
    CHECK (monitoring_health IN ('connected','disconnected','never_connected','disabled')),
  last_seen_at TEXT CHECK (last_seen_at IS NULL OR last_seen_at GLOB '????-??-??T??:??:??*Z'), updated_at TEXT NOT NULL CHECK (updated_at GLOB '????-??-??T??:??:??*Z'),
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
  pairing_expires_at TEXT CHECK (pairing_expires_at IS NULL OR pairing_expires_at GLOB '????-??-??T??:??:??*Z'),
  extension_version TEXT, protocol_version INTEGER,
  paired_at TEXT CHECK (paired_at IS NULL OR paired_at GLOB '????-??-??T??:??:??*Z'), last_seen_at TEXT CHECK (last_seen_at IS NULL OR last_seen_at GLOB '????-??-??T??:??:??*Z'),
  created_at TEXT NOT NULL CHECK (created_at GLOB '????-??-??T??:??:??*Z')
) STRICT;
