# Architecture

Companion to `PRD.md` v1.1. Open decisions are tracked in `DECISIONS.md`; items marked **(Spike 0)** are validated before they are final.

## 1. System context

```text
                 Chrome profile (one extension install each)
AI website ──► Content script ──► MV3 service worker
                                        │  chrome.runtime.connectNative
                                        ▼
                             Native host (Rust exe, one process per connection)
                                        │  named pipe, current-user ACL, per-install secret
                                        ▼
 ┌──────────────────────── Desktop app (Tauri 2) ─────────────────────────┐
 │  Rust core: commands · services · repositories · schedulers            │
 │        │                                   ▲                           │
 │        ▼ (sole DB writer)                  │ Tauri commands/events     │
 │     SQLite (WAL)                      React UI (WebView2)              │
 └────────────────────────────────────────────────────────────────────────┘
        ▲                       ▲                      ▲
   Git CLI (read-only)    Chrome launcher        Windows notifications / tray
```

## 2. Principles

1. The Rust core owns all state and all OS interaction. React renders and issues commands.
2. The desktop process is the **only** database writer. The native host and extension never touch SQLite.
3. Every boundary (extension, native host, imports, Chrome metadata, Git output) is untrusted input and is validated.
4. Time is stored as UTC instants; durations are always derived.
5. Invariants live in the database first, then in domain services, and only then in the UI.

## 3. Repository layout

Note (DEC-023): persistence and domain logic live in `crates/awm-core`, a Rust library with no Tauri dependency. `apps/desktop/src-tauri` depends on it and only wires commands. The Cargo workspace root is the repository root.


```text
ai-workspace-manager/
├── apps/
│   ├── desktop/
│   │   ├── src/ (app, components, features/*, hooks, lib, services, stores, types, styles)
│   │   └── src-tauri/src/ (commands, services, database, chrome, git, sessions,
│   │                       notifications, backup, ipc, scheduler, main.rs)
│   ├── extension/ (manifest.json, src/background, src/content/providers, src/shared, src/popup)
│   └── native-host/src/
├── packages/ (shared-types, shared-validation, shared-constants)
├── docs/
├── scripts/
├── pnpm-workspace.yaml · package.json · README.md
```

Create folders when a story needs them; do not create empty abstractions to match the diagram. Extension provider adapters live in `src/content/providers/` (single location, resolves a v1.0 inconsistency).

## 4. Desktop backend layers (Rust)

| Layer | Responsibility | Rule |
|---|---|---|
| commands | Tauri command handlers, argument validation | Thin; no business logic |
| services | Domain rules (sessions, sprints, quota, backup) | Pure where possible; unit-tested |
| repositories | SQL access (SQLx or rusqlite, DEC-004) | Only layer that issues SQL |
| schedulers | Heartbeats, reset reminders, backups, optional Git refresh | One scheduler task; wake-aware |
| ipc | Named-pipe server for native hosts | Authenticates and schema-validates every message |
| platform | Chrome discovery/launch, Git runner, notifications, tray, shortcuts | Behind traits so they can be faked in tests |

Errors use one typed error enum mapped to stable codes the UI can display.

Chrome (`awm_core::chrome`): `discovery` (executable and user data directory), `local_state` (untrusted JSON parser), `launch` (argument vectors through a `ProcessRunner`), `env` (the `Environment` trait with an in-memory implementation). Everything that touches the machine goes through `Environment` or `ProcessRunner`, so it is tested with fixtures and fakes. The launcher refuses profiles that do not exist on disk and passes `--user-data-dir` only for a user-chosen directory.

## 5. Frontend

- React 19, Vite, TypeScript strict, Tailwind, Lucide.
- `services/` defines interfaces (for example `SessionService`); a Tauri implementation and a fake implementation exist so components are testable without Tauri.
- Zustand for ephemeral UI state; TanStack Query for command results with explicit invalidation after mutations.
- Forms: React Hook Form with Zod schemas shared from `packages/shared-validation`.
- Markdown notes are rendered through a sanitizer; no raw HTML.
- Windows: `main` and `quick-capture`. Quick Capture is created lazily or pre-warmed per DEC-009 after measurement.

## 6. Time and session engine

- Start writes `started_at` (UTC) and `last_heartbeat_at` in one transaction. The unique index guarantees one running session per workspace.
- A heartbeat updates `last_heartbeat_at` about every 60 s. The UI timer is cosmetic: it displays `now − started_at` and re-syncs on focus and resume.
- Stop writes `ended_at`, status and optional summary. Duration = `ended_at − started_at`, clamped at zero with `clock_anomaly` set if negative.
- **Recovery:** at launch, any `running` session whose process did not exit cleanly produces a prompt: keep time until now (`recovered_keep`) or end at last heartbeat (`recovered_truncated`).
- Sleep and resume: handled by deriving elapsed time from timestamps, never counting ticks.
- Statistics: sessions are clipped to local-day boundaries using the configured IANA zone, so midnight and DST are handled in one tested module.

## 7. Quota subsystem

- `quota_events` is the append-only log; `workspace_quota_state` is the materialized current state, updated in the same transaction.
- Manual actions and extension events go through the same service, which deduplicates by `dedupe_key`.
- Reset countdown shows only when `reset_kind` is `provider_explicit`, `configured_rule` or `manual`, labelled accordingly. `unknown` shows no countdown.
- The scheduler loads pending reminders from state at startup and after resume; late reminders fire with context or are dropped if stale.

## 8. Extension and native host (Spike 0)

- Extension: detection and transport only. One adapter per provider, scoped selectors, debounced MutationObserver, no conversation text read.
- Offline queue: bounded queue (200) in `chrome.storage.local` with idempotency keys and original detection timestamps. Flushed in order on reconnect.
- Native host: tiny Rust binary. Reads length-prefixed JSON from stdin, validates against the versioned schema, forwards over the named pipe, and relays acknowledgements. No database access, no shell, no arbitrary paths.
- Pipe security: owned by the desktop app, ACL limited to the current user SID, handshake with a per-install secret stored in a user-only file. Localhost TCP is rejected as a baseline.
- Registration: per-user (`HKCU`) host manifest with `allowed_origins` containing only the pinned extension ID. No elevation. Uninstall removes registry key and manifest and keeps user data.
- Pairing: extension-generated `install_id` plus a short code confirmed in the desktop app.
- Protocol: envelope with `v`, `type` (closed enum), `id`, `installId`, `sentAt`, `payload`. Max 64 KB, rate limited. Version mismatch produces an update prompt.

## 9. Git runner

- Locate Git, validate by running it, allow a custom path.
- Invocation uses argument vectors, `GIT_OPTIONAL_LOCKS=0`, `-c core.fsmonitor=false`, a minimal environment, hooks not executed, and a timeout and output cap for large repositories.
- Parse porcelain v2 output (`-z` where available) so unusual filenames are safe.
- All results are marked as of the last fetch for ahead/behind.

## 10. Backup and restore

- Backup: SQLite Online Backup API to a temp file, `PRAGMA integrity_check`, record SHA-256, rename into place, prune by retention, write `backup_history`.
- Restore: validate the file, refuse a newer schema, take a `pre_restore` backup, swap atomically after closing connections, reopen, rebuild timers and reminders.
- Import treats settings as untrusted (`trust = imported_unconfirmed`).

## 11. Packaging

- Windows installer (Tauri bundler, decision on NSIS or WiX after Spike 0) installs the app, the native host binary and its manifest, and registers the host under HKCU.
- Upgrade rewrites the manifest path and keeps the registration valid. Uninstall removes registration and leaves the database.
- Code signing decision recorded in DEC-012. Unsigned builds document the SmartScreen warning.
- Notifications are tested only in the installed build.

## 12. Observability

Structured logs (rotating files in the app data directory), a Diagnostics page, and a diagnostics bundle export. No telemetry.

## 13. Dependency policy

Before adding a package: confirm it supports the stack and is maintained, prefer platform capabilities, avoid duplicates, justify it in the pull request. No UI library that duplicates the Tailwind design system.
