# Product Backlog

Source of truth for stories. Sprint grouping and ordering are in `SPRINTS.md` and `ROADMAP.md`; requirement mapping is in `TRACEABILITY.md`.

**Statuses:** Backlog · Ready · In Progress · In Review · Done · Blocked.
**Estimates:** Fibonacci (1, 2, 3, 5, 8, 13). 13-point stories must be split.
**Rule:** never mark a story Done until every acceptance criterion is verified. A UI that looks right with missing functionality is not Done.

New or changed in v1.1 are tagged **NEW** or **CHANGED**.

## Definition of Ready

Objective clear · dependencies identified · acceptance criteria exist · technical assumptions documented · testable.

## Definition of Done

Implementation finished · TypeScript strict passes · Rust compiles and clippy clean where relevant · unit tests pass · integration tests pass where relevant · UI states handled (loading, empty, error) · errors handled · no secrets exposed · docs updated · traceability updated · no unrelated regressions.

## Summary

| Sprint | Stories | Points |
|---|---|---|
| 0 Foundation | 0001, 0002, 0003, 0004, 0005, 0010 | 30 |
| 1 Database | 0101–0107 | 34 |
| 1.5 Spike 0 | 0151 | 8 |
| 2 Chrome | 0201–0206 | 31 |
| 3 Workspaces and projects | 0301–0306, 0306b | 33 |
| 4A Planning core | 0401, 0402, 0403, 0403b, 0403c, 0404, 0407 | 35 |
| 4B Kanban and data safety | 0405, 0406, 0901–0904 | 34 |
| 5 Sessions | 0501–0507 | 39 |
| 6 Git | 0601–0607 | 32 |
| 7A Manual quota and background | 0709, 0710, 0711, 0801–0803 | 28 |
| 7B Extension foundation | 0701, 0703, 0703b, 0704a, 0704b, 0708 | 32 |
| 7C Provider detection | 0702, 0705, 0706, 0707, 0110 | 31 |
| 8 Desktop experience | 0804–0808, 0507b | 32 |
| 9 Release | 0210, 0905–0909 | 28 |
| **Total** | | **427** |

---

# SPRINT 0 — Foundation

### US-0001 Initialize monorepo
`P0 · 5 pts · Deps: none · Status: Done`
**Story:** As a developer, I want a structured monorepo so desktop, extension and native host build independently.
- [x] pnpm workspace configured
- [x] Desktop, extension, native-host and shared-types packages created
- [x] Root scripts configured (`build`, `typecheck`, `lint`, `format`, `check`, `rust:check`, `progress`)
- [x] TypeScript strict, ESLint, Prettier configured
- [x] Builds are environment-independent (verified from a clean copy with `--frozen-lockfile` on Linux)
- [x] **NEW** Extension manifest `key` generated and pinned (ID `bffbefajnnmbfldnpgdndhaalggahalh`, DEC-016)

**Tests:** `pnpm check` passes (format, lint, typecheck, build, extension ID).
**Verified on Linux** (JS checks, `cargo check`, `cargo test`). Windows is verified at the Windows checkpoint (DEC-024).

### US-0002 Configure Tauri
`P0 · 5 pts · Deps: 0001 · Status: Done`
**Story:** As a developer, I want a running Tauri 2 shell so features have a runtime to land in.
- [x] Tauri 2 starts, React renders, Rust backend compiles (debug build launched under a virtual display on Linux; the window rendered the shell)
- [x] Development and production commands work: `pnpm app:dev` and `pnpm app:build` verified on Windows 11 (NSIS installer, 2.87 MiB, installs without administrator rights and uninstalls cleanly)
- [x] App metadata (name, identifier `com.aiworkspacemanager.desktop`) and window sizing (1280x800, minimum 900x600) configured
- [x] Capabilities start minimal (`core:default` only); strict CSP in production, relaxed only for the dev server
- [x] Thin command layer with stable error codes (`app_info`); logic stays in `awm-core`

**Tests:** 2 command tests (`src-tauri`), 1 error-code test, plus a manual launch with screenshots (kept outside the repository).
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0003 Build application shell
`P0 · 5 pts · Deps: 0002 · Status: Done`
**Story:** As a user, I want navigation and layout so I can move around the app.
- [x] Sidebar with collapsible state, navigation (three groups, nine pages), header, content layout
- [x] Dark theme (default); initial light theme via a header toggle (persistence lands in US-0808)
- [x] Footer shows app version and database schema version (`AppStatus`, through the services layer)
- [x] Loading state (inside the shell) and error states (page crash and unknown route stay inside the shell)
- [x] Accessibility basics: landmarks, `aria-current`, `aria-expanded`, skip-to-content, visible focus, reduced-motion

**Tests:** 8 component tests (navigation, redirect, active link, not found, collapse, theme, loading, crash containment) under jsdom.
**Seen in a real window** (Tauri on Linux, WebKitGTK): dark, light and collapsed states render correctly (screenshots kept outside the repository).
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0004 Build reusable UI components
`P1 · 8 pts · Deps: 0003 · Status: Backlog`
**Story:** As a developer, I want a small component set so screens stay consistent.
- [ ] Button, Input, Select, Dialog, Dropdown, Tooltip, Badge, Tabs, Table, Toast, Empty state, Skeleton
- [ ] Visible keyboard focus; contrast checked in both themes; reduced-motion respected

**Tests:** Vitest browser-mode component tests; axe check.

### US-0005 Testing infrastructure
`P0 · 5 pts · Deps: 0001 · Status: In Progress`
**Story:** As a developer, I want tests and CI so regressions are caught.
- [x] Vitest configured (`pnpm test`; 6 tests passing)
- [ ] Browser-mode testing configured (needs a browser download and the first React components, so it lands with US-0003/US-0004)
- [ ] Playwright configured (same constraint)
- [x] Rust test commands configured and passing on Linux and on Windows 11 (`pnpm rust:test`, `pnpm rust:lint`)
- [x] CI workflow written (`.github/workflows/ci.yml`; runs on Windows; **not yet run on GitHub**)
- [x] Lint and type-check scripts
- [x] Test coverage reporting (`pnpm test:coverage`)

**Tests:** shared-types protocol constants; extension ID derivation and manifest permissions.

### US-0010 Decide i18n scope — NEW
`P0 · 2 pts · Deps: none · Status: Done`
**Story:** As the product owner, I want a clear localization decision so Settings does not promise what does not exist.
- [x] DEC-013 recorded: English only for the MVP
- [x] PRD FR-054 updated; Settings shows no language selector in the MVP

**Tests:** n/a (decision record).

**Sprint 0 exit:** the app launches on Windows and the structure is ready for features.

---

# SPRINT 1 — Database and core domain

### US-0101 SQLite initialization
`P0 · 5 pts · Deps: 0002 · Status: Done`
**Story:** As a user, I want my data stored reliably on disk.
- [x] Database location configured in the per-user app data directory (`Store::open`; verified in the running app: `<app data>/com.aiworkspacemanager.desktop/awm.db`)
- [x] Per-connection pragmas (foreign keys, busy timeout 5000 ms, synchronous NORMAL) and WAL
- [x] Safe connection management (single connection behind a mutex that survives a panic in another holder); clear typed errors with stable codes

**Tests:** `tests/connection.rs` and `tests/store.rs`; the running app showed `DB v6` in the sidebar footer.

### US-0102 Migration system
`P0 · 5 pts · Deps: 0101 · Status: Done`
- [x] Versioned SQL migrations with history (`schema_migrations`) and `user_version`
- [x] Transactional execution; a failing migration rolls back completely and reports the version
- [x] Checksums detect edited migrations; databases from a newer app are refused
- [x] Pre-upgrade hook for the `pre_migration` backup (skipped for fresh databases; a failing hook stops the upgrade)

**Tests:** 8 tests in `tests/migrations.rs` (empty to latest, idempotent, populated upgrade, failure injection, tampering, newer schema, hook).

### US-0103 Create core entities
`P0 · 8 pts · Deps: 0102 · Status: Done`
- [x] Migrations 0001 to 0004 from `DATABASE.md` implemented as files in `crates/awm-core/migrations/` (generated timestamp and date CHECKs on every `*_at` and `*_on` column)
- [x] `updated_at` triggers for every table that has one (migration 0005)
- [x] Providers seeded (Claude, ChatGPT, DeepSeek, Grok, Gemini, Perplexity, Custom) (migration 0006)

**Tests:** `tests/entities.rs` round-trips every entity.
**Note:** the migration files are the implementation; keep `DATABASE.md` in sync when adding migrations.

### US-0104 Repository and service architecture
`P0 · 5 pts · Deps: 0103 · Status: Done`
- [x] Repository (`repo/`), domain service (`service/`) and command (`src-tauri/commands`) layers, with providers and settings as the first complete slices. Sprint 3 reuses the pattern
- [x] Shared validation: Rust rules plus a Zod mirror in `packages/shared-validation`, both tested against one fixture file (`fixtures/validation-cases.json`), including NBSP, BOM and emoji
- [x] Consistent typed errors: `CoreError` with stable codes, to `CommandError`, to `ServiceError`; native responses are validated with Zod at the boundary
- [x] Time and ids: `Clock` trait (system and fixed) and UUIDv7 `new_id()`

**Tests:** services, validation contract (Rust and TypeScript), error codes, Tauri service tests with a mocked `invoke`. A test caught a real bug (`setSetting` threw synchronously instead of rejecting).

### US-0105 Seed and development fixtures
`P1 · 3 pts · Deps: 0103 · Status: Done`
- [x] Dev sample data: six workspaces (one per provider), seven projects, sprints, 35 tasks, finished sessions, one running session and one exhausted quota
- [x] Enabled only in debug builds with `AWM_SEED_DEV=1`; refuses to run on a database that already has workspaces
- [x] Test cleanup helper (`clear_all`) that keeps providers, settings and backup history

**Tests:** seeds under every constraint, refuses to double-seed, cleanup then reseed. Verified in the running app (DB held 6 workspaces, 7 projects, 35 tasks).

### US-0106 Schema hardening tests — NEW
`P0 · 5 pts · Deps: 0103 · Status: Done`
**Story:** As a developer, I want invariants proven in the database so UI bugs cannot corrupt data.
- [x] Second running session in a workspace is rejected
- [x] Second active sprint in a project is rejected
- [x] Task cannot reference another project's sprint
- [x] Session cannot reference another workspace's project or another project's task
- [x] Active project must belong to its workspace
- [x] Session start requires active project; project switch and archive blocked while running
- [x] Enum CHECKs and timestamp formats reject bad values

**Tests:** 27 tests in `tests/constraints.rs`, each with a negative case. Mutation-checked: removing the running-session index or the same-project foreign key target makes tests fail.

### US-0107 Structured logging — NEW
`P0 · 3 pts · Deps: 0002 · Status: Done`
- [x] Rotating log files (1 MB each, 5 files); level via `AWM_LOG` (`error`, `warn`, `info` default, `debug`, `trace`)
- [x] `Redacted<T>` wrapper keeps sensitive values (notes, titles, settings) out of logs; no ANSI codes in files; no telemetry
- [x] Log location documented: `<app data>/com.aiworkspacemanager.desktop/logs/awm.log` (Windows: under `%APPDATA%`)

**Tests:** rotation and retention, rotation resuming from an existing file, redaction never reaches the file. Verified in the running app.

# SPRINT 1.5 — Spike 0 (see `SPIKE-0.md`)

### US-0151 Native Messaging and extension spike — NEW
`P0 · 8 pts · Deps: 0002, 0101 · Status: Backlog`
**Story:** As a developer, I want the riskiest integration validated early so the roadmap is based on facts.
- [ ] S1 to S8 from `SPIKE-0.md` executed within five working days
- [ ] ADRs written (distribution, per-user registration, IPC, offline queue, pairing, protocol versioning, provider accept/reject)
- [ ] Exit gate decision recorded and PRD scope updated if required
- [ ] Prototype code explicitly not merged as production code

**Tests:** scripted soak test for reconnect and queue flush; clean-VM install test.

---

# SPRINT 2 — Chrome profile management

### US-0201 Detect Chrome installation
`P0 · 3 pts · Deps: 0002 · Status: Done`
- [x] Check the default install locations from the PRD (`%LOCALAPPDATA%`, `%PROGRAMFILES%`, `%PROGRAMFILES(X86)%`), derived from environment variables, never hard-coded
- [x] Detect the executable; a missing Chrome is reported with the paths that were searched
- [x] Custom executable path supported: it wins, is never silently replaced, and must be named `chrome.exe` (or a Linux equivalent) and exist
- Registry lookup was dropped from the criteria (DEC-027): the PRD lists only the three paths, and the custom path covers other installs

**Tests:** 7 tests in `tests/chrome.rs` with an in-memory environment.

### US-0202 Discover user data directory
`P0 · 5 pts · Deps: 0201 · Status: Done`
- [x] Default directory (`%LOCALAPPDATA%\Google\Chrome\User Data`) and a custom directory
- [x] `Local State` located; each failure has its own code: directory not found, missing, `Local State` missing, unreadable, malformed
- [x] Custom paths and imported values are validated; values from an unconfirmed import are ignored

**Tests:** discovery, error-path and settings-trust tests.

### US-0203 Parse Chrome profiles
`P0 · 8 pts · Deps: 0202 · Status: Done`
- [x] Directory names, display names, user name, avatar index (Chrome's own avatar images are not loadable, so the UI shows initials)
- [x] `Default` and numbered profiles; Chrome's own order, falling back to natural order; last-used flag
- [x] Deleted profiles detected (`existsOnDisk`, and registered workspaces whose profile is gone)
- [x] No duplicate entries (case-insensitive); profiles sharing a display name are flagged so the UI can show the directory
- [x] Untrusted input: unsafe directory names ignored with a warning that does not echo them, text truncated and stripped of control characters, odd JSON shapes never panic

**Tests:** 13 parser tests including malformed and hostile fixtures.

### US-0204 Profile registration UI
`P0 · 5 pts · Deps: 0203, 0103 · Status: Done`
- [x] Discovered profiles listed; Register or Edit per row
- [x] Assign provider; edit workspace name and optional account label; save the mapping; confirm through a dialog
- [x] Validation with the shared rules; service errors shown in the dialog with the input kept; Escape closes and focus returns
- [x] One active workspace per Chrome profile, enforced in the core and the database

**Tests:** 14 Profiles page tests plus workspace service tests.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0205 Launch profile
`P0 · 5 pts · Deps: 0201, 0203 · Status: Done`
- [x] Launches with an argument vector (`--profile-directory=<name>`), never a shell. Verified in the running app against a fake `chrome.exe`: `Profile 1` arrives as one argument
- [x] Existing user data directory preserved: `--user-data-dir` is passed only when the user chose a custom one; a profile that does not exist on disk is never launched (Chrome would create it)
- [x] Invalid profile names (argument injection attempts) refused; specific errors for each failure
- [x] Behaviour with Chrome already running: verified on Windows with a real Chrome, signed-in sessions preserved

**Tests:** 8 launch tests plus service tests.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0206 Profiles page
`P0 · 5 pts · Deps: 0204, 0205 · Status: Done`
- [x] Table with avatar, workspace, provider, Chrome profile, status; search; provider filter; status indicators (Registered, Not registered, Profile missing); Open Chrome; Refresh
- [x] Chrome location form (custom executable and user data directory) and clear problem banners
- [x] Empty state with a direct action; missing-profile section
- FR-004 columns that depend on later features (current project, quota status, reset countdown, session status, last used) are delivered by those stories (US-0711, US-0807, US-0501 to US-0505); `TRACEABILITY.md` tracks them

**Tests:** component tests; seen in the running app.
**Windows 11 checkpoint (2026-11-22):** passed.

# SPRINT 3 — Workspaces and projects

### US-0301 Workspace management
`P0 · 5 pts · Deps: 0204 · Status: Done`
- [x] Workspace list and edit (name, provider, account label); provider assignment editable
- [x] Enable/disable; deletion safeguards (archive only, refused during a running session, frees the Chrome profile, history kept)
- [x] Workspace detail page: summary, projects with "Set active", edit dialog, enable/disable, archive with confirmation, "View workspace" link from the Profiles page

**Tests:** 8 page tests, `tests/workspace_management.rs`.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0302 Project CRUD
`P0 · 8 pts · Deps: 0301 · Status: Done`
- [x] Create (first project of a workspace becomes active), edit, archive, restore, soft delete with a confirmation dialog, search, status filter, status change from the row
- [x] Validation with the shared rules (name, description, priority, phase, real calendar dates, target not before start); names unique per workspace ignoring case and deleted projects
- [x] Typed errors shown as plain sentences; archiving or deleting during a session is refused by a database trigger and surfaced in the UI (verified in the running app)

**Tests:** 19 core service tests, 13 Projects page tests, shared date contract.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0303 Multiple projects per workspace
`P0 · 5 pts · Deps: 0302 · Status: Done`
- [x] Projects grouped by workspace; independent data per workspace; workspace and status filters
- [x] Project history: every change is recorded in the activity log and shown in the History tab in plain language

**Tests:** history tests (core), History tab test.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0304 Active project selection
`P0 · 5 pts · Deps: 0303, 0106 · Status: Done`
- [x] Select the active project ("Set active"); one per workspace enforced by the database; persisted and restored on restart (tested by reopening the store)
- [x] Archived projects cannot be activated; projects of other workspaces rejected; clearing supported
- [x] Safe switch: refused while a session runs, with a readable message (verified in the running app against the seeded running session)

**Tests:** core service tests plus UI tests.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0305 Project overview
`P0 · 5 pts · Deps: 0304 · Status: Done`
- [x] Overview page: status, phase, priority, description, dates; active sprint with a progress bar (empty sprint shows 0%, never a division error); task statistics; next action; last session (duration derived from stored instants); repository (empty state until Git integration)
- [x] Honest empty states for each card

**Tests:** overview tests (core) and page tests; verified in the running app with seeded data (40% sprint, 2h session, next action).
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0306 Project notes
`P1 · 3 pts · Deps: 0302 · Status: Done`
- [x] Create, edit, delete (with confirmation) notes by kind; newest edited first; last-updated shown
- [x] Markdown rendered by `react-markdown`: raw HTML is shown as text, links never navigate (the address is shown instead), images are not loaded (DEC-031)

**Tests:** 4 renderer security tests and notes flow tests. Verified in the running app with a hostile note.
**Windows 11 checkpoint (2026-11-22):** passed.

### US-0306b Copy handoff context — NEW
`P1 · 2 pts · Deps: 0305, 0306 · Status: Done`
- [x] Templated text built in Rust (project, workspace and provider, status, phase, sprint, last session, next action, open tasks, blockers, decisions, latest handoff note); capped lengths; plain notes excluded; no AI, no network
- [x] "Copy handoff context" button: Clipboard API, with a select-and-copy text box if the system refuses (verified in the running app on Linux: the clipboard held the correct text)

**Tests:** exact-text test, capping test, copy and fallback tests.
**Windows 11 checkpoint (2026-11-22):** passed.

# SPRINT 4A — Planning core

### US-0401 Sprint CRUD
`P0 · 8 pts · Deps: 0302 · Status: Backlog`
- [ ] Create, edit, dates, goal, start, complete, cancel, history

### US-0402 Sprint constraints
`P0 · 5 pts · Deps: 0401 · Status: Backlog`
- [ ] One active sprint per project; invalid date ranges blocked
- [ ] Unfinished tasks preserved on completion; cancel returns tasks to backlog
- [ ] Empty sprints handled; sprint associations validated

**Tests:** domain tests for each rule.

### US-0403 Task CRUD
`P0 · 8 pts · Deps: 0302 · Status: Backlog`
- [ ] Create, edit, soft delete, duplicate; priority, type, sprint, due date; search
- [ ] `sort_key` assignment with rebalance when keys grow long

**Tests:** database integration tests; ordering tests.

### US-0403b Sprint overview and retrospective — NEW
`P0 · 3 pts · Deps: 0401, 0402 · Status: Backlog`
- [ ] Overview: goal, dates, totals, completed, remaining, blocked, completion % without divide-by-zero
- [ ] Retrospective form at completion (went well, went wrong, improve, carry-over)

### US-0403c Task labels — NEW
`P1 · 3 pts · Deps: 0403 · Status: Backlog`
- [ ] Create labels per project; add and remove on tasks; filter by label

### US-0404 List view
`P0 · 5 pts · Deps: 0403 · Status: Backlog`
- [ ] Layout; group by status or priority; sort; filter; inline status changes; keyboard navigation; default view persisted

**Tests:** component and keyboard E2E.

### US-0407 Development phase
`P0 · 3 pts · Deps: 0302 · Status: Backlog`
- [ ] Configure and display project phase; separate from task status

**Sprint 4A exit:** a developer can manage a full backlog and sprint in the List view.

---

# SPRINT 4B — Kanban and data safety

### US-0405 Kanban view
`P0 · 8 pts · Deps: 0404 · Status: Backlog`
- [ ] Four columns; drag and drop; status update; reorder and preserve order
- [ ] Priority, type, sprint shown; drag cancellation handled
- [ ] Same data as List

**Tests:** drag E2E; order persistence.

### US-0406 Task detail dialog
`P0 · 5 pts · Deps: 0403 · Status: Backlog`
- [ ] Full information and edit; status, priority, sprint, due date, description, conversation URL; validation

### US-0901 Automatic backup — moved earlier
`P0 · 5 pts · Deps: 0103, 0107 · Status: Backlog`
- [ ] Daily schedule; configurable folder; Online Backup API; integrity check on copy
- [ ] History; retention pruning (default 30); failure notification hook

**Tests:** corrupt, disk-full and missing-folder cases.

### US-0902 Manual backup
`P0 · 3 pts · Deps: 0901 · Status: Backlog`
- [ ] Create, choose destination, progress, completion, failure handling

### US-0903 Restore
`P0 · 8 pts · Deps: 0902 · Status: Backlog`
- [ ] Select and validate backup; safety backup; confirm; swap safely; reopen connections
- [ ] Newer-schema backups refused; timers and sessions reconstructed after restore

**Tests:** restore round-trip; version mismatch; interruption.

### US-0904 Import/export
`P0 · 5 pts · Deps: 0902 · Status: Backlog`
- [ ] Full export and import with validation and clear errors
- [ ] Imported settings marked untrusted; path-bearing values re-confirmed

**Tests:** malicious-path import test.

**Sprint 4B exit:** both task views work and data can be backed up and restored.

---

# SPRINT 5 — Work sessions

### US-0501 Start work session
`P0 · 5 pts · Deps: 0304 · Status: Backlog`
- [ ] Manual start tied to workspace, active project, optional task; start timestamp persisted
- [ ] Second session in same workspace prevented with a clear message

### US-0502 Simultaneous sessions
`P0 · 5 pts · Deps: 0501 · Status: Backlog`
- [ ] Several workspaces run at once; one per workspace by unique index
- [ ] Independent stop; timers restored correctly

### US-0503 Accurate timer engine
`P0 · 8 pts · Deps: 0502 · Status: Backlog`
- [ ] Timestamp-based duration; no dependence on UI intervals
- [ ] Heartbeat; sleep/resume; restart and crash recovery; clock anomaly flag
- [ ] Time-zone-safe persistence

**Tests:** fake clock; resume simulation; crash simulation.

### US-0503b Recovery prompt — NEW
`P0 · 3 pts · Deps: 0503 · Status: Backlog`
- [ ] On launch after unclean exit, prompt: keep time until now, or end at last heartbeat
- [ ] Choice stored as `end_reason`

### US-0504 Stop session
`P0 · 5 pts · Deps: 0501 · Status: Backlog`
- [ ] Stop; end timestamp; duration; optional summary, files, problems, next action, related tasks (many)
- [ ] Optional task status update

### US-0505 Session history
`P0 · 5 pts · Deps: 0504 · Status: Backlog`
- [ ] List; filters by date, workspace, project; details; summary

### US-0506 Active sessions dashboard block
`P0 · 3 pts · Deps: 0501 · Status: Backlog`
- [ ] Running sessions, independent timers, stop, project and workspace links

### US-0507 Time statistics
`P1 · 5 pts · Deps: 0505 · Status: Backlog`
- [ ] Daily, weekly, per project, per workspace; configurable week start
- [ ] Midnight split and DST correct; overlap handled per workspace

**Tests:** DST fixtures.

**Sprint 5 exit:** sessions survive app closure and Windows restarts; multiple workspaces run simultaneously.

---

# SPRINT 6 — Git integration

### US-0601 Detect Git
`P0 · 3 pts · Deps: none · Status: Backlog`
- [ ] Detect executable, custom path, missing Git handled, executable validated

### US-0602 Link repository
`P0 · 5 pts · Deps: 0601, 0302 · Status: Backlog`
- [ ] Folder selection; validate; canonical path; associate with project; unlink

### US-0603 Repository information
`P0 · 5 pts · Deps: 0602 · Status: Backlog`
- [ ] Branch, commit, latest message and date, default branch where available

### US-0604 Working tree status
`P0 · 8 pts · Deps: 0603 · Status: Backlog`
- [ ] Modified, added, deleted, untracked, staged; ahead/behind (labelled as of last fetch)
- [ ] Detached HEAD; no commits; unusual filenames; worktrees

**Tests:** porcelain v2 fixtures.

### US-0605 Git UI
`P0 · 5 pts · Deps: 0604 · Status: Backlog`
- [ ] Overview, badges, change summary, latest commit, refresh action, optional periodic refresh while visible, error states

### US-0606 Open editor
`P0 · 3 pts · Deps: 0602 · Status: Backlog`
- [ ] VS Code and custom executable chosen by the user; argument vectors only; missing executable handled

### US-0607 Git hardening — NEW
`P0 · 3 pts · Deps: 0601 · Status: Backlog`
- [ ] `GIT_OPTIONAL_LOCKS=0`, `-c core.fsmonitor=false`, minimal environment, timeout and output cap
- [ ] Before/after comparison test proves the repository, including the index, is unchanged
- [ ] Hostile local config and hooks fixture does not execute

**Sprint 6 exit:** project pages show accurate local Git status without changing repositories.

---

# SPRINT 7A — Manual quota and background runtime

### US-0710 Manual quota controls
`P0 · 3 pts · Deps: 0103 · Status: Backlog`
- [ ] Mark exhausted or available; set expected reset; edit event; view history; disable detection
- [ ] Materialized state updated with the event in one transaction

### US-0709 Reset countdown
`P0 · 5 pts · Deps: 0710 · Status: Backlog`
- [ ] Explicit, configured-rule and manual resets each labelled with origin; unknown shows no countdown
- [ ] Countdown restored after restart; reminder scheduling (5 and 15 minutes, reached)
- [ ] User-configurable reset rules per provider; nothing seeded

### US-0711 Quota UI
`P0 · 5 pts · Deps: 0709 · Status: Backlog`
- [ ] Dashboard and profile status; countdown; confidence and origin indicator; last detection; monitoring health

### US-0801 System tray
`P0 · 5 pts · Deps: 0002 · Status: Backlog`
- [ ] Tray icon and menu; open dashboard; Quick Capture entry; active session info; exit; close-to-tray

### US-0802 Background runtime
`P0 · 5 pts · Deps: 0801, 0503 · Status: Backlog`
- [ ] Timers, reminders and backups continue while minimized; single instance; explicit exit only

### US-0803 Windows notifications
`P0 · 5 pts · Deps: 0802, 0709 · Status: Backlog`
- [ ] Quota exhausted, reset, reminder, backup failure; settings; late and stale reminder behaviour after sleep
- [ ] Verified in an installed build

**Sprint 7A exit:** manual quota tracking is complete and useful with no extension.

---

# SPRINT 7B — Extension foundation (gated by Spike 0)

### US-0701 Extension foundation
`P0 · 5 pts · Deps: 0151 · Status: Backlog`
- [ ] Manifest V3 with pinned key; service worker; content-script architecture; provider registry; build; dev install docs
- [ ] Bundle the service worker and content scripts into single files (the current `tsc` output keeps bare imports that Chrome cannot load)

### US-0703 Native messaging host
`P0 · 8 pts · Deps: 0151 · Status: Backlog`
- [ ] Rust host; Chrome protocol; versioned schema; strict validation; error handling
- [ ] Per-user registration manifest; `allowed_origins` limited to the pinned ID; installer registration and uninstall cleanup

### US-0703b Host-to-desktop IPC and offline queue — NEW
`P0 · 8 pts · Deps: 0703 · Status: Backlog`
- [ ] Named pipe with current-user ACL; per-install secret handshake; six concurrent hosts
- [ ] Extension queue (200, idempotency keys, original timestamps) flushes in order
- [ ] Unauthenticated clients rejected

**Tests:** protocol integration; flood and malformed message tests.

### US-0704a Pairing — CHANGED (split from 0704)
`P0 · 3 pts · Deps: 0703b · Status: Backlog`
- [ ] Extension shows short code; desktop confirms and binds `install_id` to a workspace; expiry and attempt limits

### US-0704b Reconnection and status — CHANGED
`P0 · 3 pts · Deps: 0704a · Status: Backlog`
- [ ] Disconnect detection; backoff reconnect; registration status; re-pairing after reinstall

### US-0708 Quota event processing
`P0 · 5 pts · Deps: 0703b, 0710 · Status: Backlog`
- [ ] Receive, validate provider mapping, persist, deduplicate, update state, record source

---

# SPRINT 7C — Provider detection

Each provider ships only if Spike 0 and fixtures show acceptable false-positive behaviour; otherwise it is documented as unsupported.

### US-0702 Detection engine
`P0 · 8 pts · Deps: 0701 · Status: Backlog`
- [ ] Provider-specific interfaces; scoped selectors; debounced MutationObserver; confidence scoring; duplicate prevention; fixture tests

### US-0705 Claude detection
`P0 · 5 pts · Deps: 0702, 0708 · Status: Backlog`
- [ ] Page identification; limit indicators; explicit reset if shown; confidence; fixtures including near-miss pages; manual fallback

### US-0706 ChatGPT detection
`P1 · 5 pts · Deps: 0702, 0708 · Status: Backlog`
- [ ] Same acceptance as 0705 for ChatGPT

### US-0707 DeepSeek and Grok detection
`P1 · 8 pts · Deps: 0702, 0708 · Status: Backlog`
- [ ] Adapters, tests, unsupported-state handling, detection documentation

### US-0110 Diagnostics page — NEW
`P0 · 5 pts · Deps: 0703b · Status: Backlog`
- [ ] Chrome path, native host registration, extension connection per workspace, last event, schema version, backup status, versions
- [ ] Export diagnostics bundle (logs, versions; no conversation text)

**Sprint 7C exit:** at least one provider works end to end, or manual-only is declared. Never claim universal detection.

---

# SPRINT 8 — Desktop experience

### US-0804 Command palette
`P0 · 8 pts · Deps: 0003 · Status: Backlog`
- [ ] `Ctrl + K`; search; keyboard selection; Escape; context-aware actions; no-result state
- [ ] **CHANGED** Navigation shortcuts (`Ctrl + 1` to `5`, `Ctrl + N`, `Ctrl + Shift + N`, `Ctrl + ,`)

### US-0805 Global shortcuts
`P1 · 5 pts · Deps: 0801 · Status: Backlog`
- [ ] Quick Capture default `Ctrl + Alt + Space`; no default global session shortcut
- [ ] Configuration, collision detection, registration failure feedback

### US-0806 Quick Capture window
`P0 · 8 pts · Deps: 0805, 0304 · Status: Backlog`
- [ ] Small independent window; title, workspace, project, priority, due date; quick note mode; last-used defaults
- [ ] Validation; input preserved on failure; closes on success; saves without opening dashboard
- [ ] Lazy versus pre-warmed decision measured (DEC-009)

### US-0807 Dashboard completion
`P0 · 5 pts · Deps: 0711, 0506 · Status: Backlog`
- [ ] Workspace cards, statistics, active sessions, project overview, quota countdowns, quick actions, upcoming resets

### US-0808 Theme and preferences
`P1 · 3 pts · Deps: 0004 · Status: Backlog`
- [ ] Dark and light; persisted; consistent styling

### US-0507b Activity feed — NEW
`P1 · 3 pts · Deps: 0505 · Status: Backlog`
- [ ] Events from FR-066 shown with filters; retention job

**Sprint 8 exit:** it feels like a desktop tool, not a web page in a window.

---

# SPRINT 9 — Release

### US-0210 First-run wizard and setup health check — NEW
`P1 · 5 pts · Deps: 0206, 0110 · Status: Backlog`
- [ ] Detect Chrome, assign workspaces, optional extension step, health check summary, skippable

### US-0905 Windows startup
`P1 · 3 pts · Deps: 0802 · Status: Backlog`
- [ ] Optional startup launch; start minimized; no duplicate processes

### US-0906 Performance testing
`P0 · 5 pts · Deps: 0807 · Status: Backlog`
- [ ] Startup, idle memory (process tree sum), idle CPU, dashboard responsiveness, 10,000-task list, background monitoring
- [ ] Bundle size: the UI builds to one 596 KB chunk (180 KB gzip); code-split if startup time suffers

### US-0907 Security review
`P0 · 5 pts · Deps: all features · Status: Backlog`
- [ ] Walk `SECURITY.md` checklist: capabilities, extension permissions, native messaging, paths, Git safety, no secret storage, backup privacy

### US-0908 Release packaging
`P0 · 5 pts · Deps: 0703, 0907 · Status: Backlog`
- [ ] Installer, icon, native host registration, extension instructions, uninstall cleanup, database preserved, upgrade and fresh-install tests
- [ ] Signing decision (DEC-012) applied or SmartScreen warning documented

### US-0909 Documentation
`P0 · 5 pts · Deps: all features · Status: Backlog`
- [ ] Install, user guide, extension setup, troubleshooting, backup/restore, developer setup, architecture

**Sprint 9 exit:** a fresh Windows machine can install, configure, use, back up and restore the app without developer tools.
