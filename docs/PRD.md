# AI Workspace Manager — Product Requirements Document

**Version:** 1.1 (supersedes 1.0)
**Status:** Approved for implementation planning
**Platform:** Windows 11
**Type:** Local-first desktop productivity application
**Primary users:** Developers working with multiple AI assistants

> This file is authoritative with `ARCHITECTURE.md`, `DATABASE.md`, `SECURITY.md`, `TESTING.md`, `BACKLOG.md`, `SPRINTS.md`, `ROADMAP.md`, `TRACEABILITY.md` and `DECISIONS.md`. Never silently change a requirement: explain the limitation, propose an alternative, record it in `DECISIONS.md`, update this PRD, then update affected stories.

---

## 0. Change log from v1.0

Items marked **[REVIEW]** came from the PRD review and are open to reversal through `DECISIONS.md`.

| # | Change | Reason |
|---|---|---|
| C1 | Quota tracking is **manual-first**. Manual tracking is P0. Automatic detection (extension) is P0 only for the one provider that passes Spike 0, otherwise P1. **[REVIEW]** | Provider markup is outside our control |
| C2 | Added **Spike 0** (Native Messaging and extension risks) before Chrome work | Riskiest integration seam |
| C3 | Database constraints strengthened (partial unique indexes, CHECKs, composite FKs, STRICT, soft delete) | Original schema did not enforce stated invariants |
| C4 | Crash and reboot recovery semantics defined (heartbeat plus user choice) | Previously undecided |
| C5 | Switching or archiving a project while a session runs is **blocked** | Previously undefined |
| C6 | Default Quick Capture shortcut changed to `Ctrl + Alt + Space`; session toggle has **no** default global shortcut | Collisions with IMEs, launchers and Save As |
| C7 | New requirements FR-063 to FR-069 (diagnostics, onboarding, handoff copy, activity feed, conversation URL, logging, updates policy) | Gaps found in review |
| C8 | Backup and restore moved earlier in the roadmap | Data safety before data accumulates |
| C9 | Sprint 4 and Sprint 8 split; Sprint 7 split in three | Overloaded sprints |
| C10 | Terminology fixed: *workspace* is the entity, *Chrome profile* is a property of it | Prevents naming drift in code |

---

## 1. Product vision

### 1.1 Problem

Developers use several AI platforms, often with separate accounts in dedicated Chrome profiles. This causes:

- Forgetting which Chrome profile holds which AI account.
- Losing track of free quota exhaustion and reset times.
- Forgetting which project is assigned to which AI account.
- Losing development progress, last task and next action between conversations.
- No record of time spent per assistant.
- Context loss when switching projects.
- Forgetting which Git repository belongs to which project.

Existing project tools are too heavy for this workflow.

### 1.2 Solution

A lightweight Windows desktop app that is the management layer for multiple AI workspaces. A **workspace** is one Chrome profile plus one AI account. The app manages:

1. Chrome profile discovery and launching.
2. AI quota tracking (manual-first, with optional automatic detection).
3. Independent projects per workspace.
4. Sprint and task tracking.
5. Manual work sessions.
6. Read-only Git monitoring.
7. Quick Capture.
8. Windows notifications.
9. Local database with automatic backups.

### 1.3 Principles

| Principle | Meaning |
|---|---|
| Local-first | Essential data stays on the user's computer |
| Lightweight | No unnecessary services or dependencies |
| Keyboard-first | Common actions need no mouse |
| Privacy-first | Never collect AI conversations or credentials; no telemetry |
| Independent workspaces | Each workspace owns its projects and tasks |
| Reliable | No loss of sessions or progress after restart or crash |
| Extensible | New providers are easy to add |
| Honest | Estimates are never shown as confirmed facts |

### 1.4 Glossary

| Term | Definition |
|---|---|
| Workspace | One Chrome profile plus one AI provider account. The primary entity |
| Chrome profile | A browser profile directory (`Default`, `Profile N`). A property of a workspace |
| Provider | An AI platform (Claude, ChatGPT, ...) |
| Account label | User-defined label for the provider account |
| Project | Work item set belonging to exactly one workspace |
| Phase | Project development phase. Separate from task status |
| Session | A manual, timestamped work period in one workspace |
| Extension install | One extension installation in one Chrome profile |

---

## 2. Target users

**Primary persona:** a developer who uses several AI platforms, keeps multiple Chrome profiles, works on several projects, uses AI for planning, architecture, implementation and debugging, follows Scrum or similar, watches free quotas, and prefers keyboard shortcuts and a minimal UI.

**Goals:** open the right AI account quickly; know which accounts are available; resume previous work; see project progress; track working time; keep important notes.

---

## 3. Scope

### 3.1 MVP features

| ID | Feature | Priority |
|---|---|---|
| F-001 | Chrome profile discovery | P0 |
| F-002 | Chrome profile management | P0 |
| F-003 | AI provider management | P0 |
| F-004 | Quota tracking (manual, with reset countdown and notifications) | P0 |
| F-004b | Automatic quota detection | P0 for providers validated in Spike 0, otherwise P1 |
| F-005 | Chrome extension and native messaging | P0 gated by Spike 0 |
| F-006 | Project management | P0 |
| F-007 | Sprint management | P0 |
| F-008 | Task management | P0 |
| F-009 | List and Kanban views | P0 |
| F-010 | Manual work sessions | P0 |
| F-011 | Simultaneous work sessions | P0 |
| F-012 | Session history | P0 |
| F-013 | Windows notifications | P0 |
| F-014 | System tray | P0 |
| F-015 | Global command palette | P0 |
| F-016 | Quick Capture | P0 |
| F-017 | Git integration (read-only) | P0 |
| F-018 | Automatic backups | P0 |
| F-019 | Import/export | P0 |
| F-020 | Dark/light themes | P1 |
| F-021 | Daily/weekly statistics | P1 |
| F-022 | Global keyboard shortcuts | P1 |
| F-023 | Startup with Windows | P1 |
| F-024 | Diagnostics and logging | P0 |
| F-025 | First-run onboarding | P1 |
| F-026 | Handoff context copy | P1 |
| F-027 | Activity feed | P1 |

P0 = required for the first usable release. P1 = desirable for first release; may follow once the essential workflow works.

### 3.2 Out of scope for MVP

Cloud sync, authentication, subscription management, AI API integrations, AI conversation sync, automatic Git commits, Git push/pull, GitHub OAuth, remote collaboration, multi-user workspaces, mobile app, automatic code analysis, auto-update (decision pending, see DEC-014), localization beyond English (DEC-013: English only).

---

## 4. Core concepts

### 4.1 Workspace

```text
Workspace
├── Chrome profile
├── AI provider and account label
├── Quota state
├── Projects
│   ├── SaaS Boilerplate
│   ├── Folya API
│   └── ProjectDock
└── Activity history
```

Rules:

- One Chrome profile belongs to one workspace.
- One workspace has one provider/account.
- A workspace has many projects but exactly one active project at a time (stored explicitly in the database).
- Each project has its own backlog and sprints.
- A workspace has at most one running session. Different workspaces may run sessions simultaneously.

### 4.2 Project

Fields: name, description, status, priority, start date, target date, current phase, notes, created/updated dates. Repository path, URL and default branch live in the linked Git repository record. Current sprint is derived.

Statuses: Active, Paused, Completed, Archived.

### 4.3 Development phases

Planning, Research, Architecture, Development, Testing, Bug Fixing, Code Review, Deployment, Maintenance, Completed. A project has one current phase. Phase and task status are different concepts and are never mixed.

### 4.4 Task

Statuses: Todo, In Progress, Blocked, Done. Priorities: Low, Medium, High, Urgent. Types: Feature, Bug, Improvement, Research, Technical Debt, Documentation, Testing.

Fields: title, description, status, priority, type, project, sprint, due date, estimated duration, labels, optional conversation URL, created/updated/completed dates, sort key. **Actual duration is derived from sessions, not stored.**

### 4.5 Sprint

Fields: name, number, goal, start/end dates, status, retrospective (went well, went wrong, improve), tasks and completion percentage (derived). Statuses: Planned, Active, Completed, Cancelled.

Rules:

- One active sprint per project.
- A sprint belongs to one project. Tasks may only reference sprints of their own project.
- Tasks without a sprint stay in the backlog.
- Completing a sprint never marks unfinished tasks done.
- Cancelling or deleting a sprint returns its tasks to the backlog.

### 4.6 Behaviour decisions (previously open)

| Situation | Behaviour |
|---|---|
| Switch active project while session running | Blocked until the session is stopped |
| Archive or delete project with running session | Blocked until the session is stopped |
| Task deleted | Soft delete; sessions keep their reference |
| Session running when app closed unexpectedly or Windows rebooted | On next launch ask: keep time until now, or end at last heartbeat (written about every 60 s) |
| System clock moves backward or jumps | Duration clamped at zero, session flagged `clock_anomaly` |
| Session crosses midnight | Statistics split at local-day boundaries at query time |
| Week start | Configurable, default Monday |
| Overlapping sessions | Reported per workspace; aggregate "tracked time" shown separately, never as exclusive working time |
| Multiple quota windows | MVP models one window per workspace; schema keeps a window label for later |

---

## 5. Functional requirements

### EPIC 01 — Chrome profile management

- **FR-001 Discovery.** Locate Chrome executable and user data directory (default locations are candidates, never assumptions). Read `Local State`, discover `Default`, `Profile N`, display names and avatar metadata, detect removed profiles, allow manual refresh. Profile metadata is untrusted external data.
- **FR-002 Registration.** Assign a provider (Claude, ChatGPT, DeepSeek, Grok, Gemini, Perplexity, Custom) to each profile. Editable.
- **FR-003 Launch.** Launch with `chrome.exe --profile-directory=<name>` using the discovered executable and existing user data directory. Never create a new user data directory. Validate the profile name against a strict pattern and pass it as an argument, never through a shell.
- **FR-004 Profiles table.** Columns: avatar, workspace name, provider, Chrome profile, current project, quota status, reset countdown, session status, last used, actions (open Chrome, view workspace, edit provider, refresh metadata, enable/disable monitoring).

### EPIC 02 — Quota tracking

- **FR-005 Provider adapters.** Each provider has an independent adapter (`id`, `name`, `supportedDomains`, `detectQuotaState(document)`). No universal DOM detector.
- **FR-006 States.** `available`, `limit_reached`, `reset_pending`, `unknown`, `monitoring_unavailable`. The UI distinguishes confirmed from estimated.
- **FR-007 Automatic detection.** The extension identifies supported sites, observes targeted page regions with MutationObserver, detects provider-specific limit indicators, extracts an explicit reset if shown, and sends a structured event. It never reads or transmits conversation content and never scans the whole page continuously.
- **FR-008 Confidence.** Each result carries provider ID, status, detected time, optional reset time, confidence (`high|medium|low`) and evidence type (`provider_message|provider_timestamp|manual`). A guessed reset is never shown as confirmed.
- **FR-009 Reset tracking.** Record the exhaustion timestamp; store an explicit provider reset if given; otherwise compute an estimate only from a user-configured rule; allow manual correction; allow marking available; keep history. Every stored reset states its origin (`provider_explicit|configured_rule|manual|unknown`). No universal reset interval is ever hard-coded.
- **FR-010 Notifications.** Exhausted, reset approaching (5 or 15 minutes), reset reached, available again, detection unavailable. Configurable per provider. After sleep or resume, missed reminders fire late with context, or are suppressed if stale.
- **FR-011 Manual fallback.** The user can always mark exhausted or available, set a reset, correct a detection and disable automatic detection. Automatic monitoring is supplementary.

### EPIC 03 — Chrome extension (gated by Spike 0)

- **FR-012 Architecture.** Manifest V3, TypeScript, independently buildable. The extension contains no business logic beyond detection and transport.
- **FR-013 Native Messaging.** Content script → service worker → Chrome Native Messaging → Rust native host → desktop app (named pipe, see `ARCHITECTURE.md`) → SQLite. The host is a separate executable registered per user. Allowed origins are limited to the pinned extension ID. All messages are validated and versioned. No shell commands, no file paths from the extension.
- **FR-014 Profile mapping.** Each Chrome profile has its own extension install. Mapping uses explicit pairing: the extension shows a short code, the user enters it in the desktop app, which binds the install to a workspace. Never infer the profile directory from page scripts.
- **FR-015 Permissions.** Minimum: `nativeMessaging`, `storage`, `activeTab` only where needed, host permissions for supported sites. No cookies, passwords, tokens or conversation content.

### EPIC 04 — Projects

- **FR-016 CRUD.** Create, edit, archive, restore, delete (with confirmation), search, filter by status, switch active project.
- **FR-017 Active project.** One per workspace. On switch: preserve tasks, sprints, sessions and notes; stop associating new sessions with the old project; load the new project's sprint and task. Blocked while a session runs.
- **FR-018 Overview.** Name, status, current sprint, completion, phase, open and blocked tasks, next action, linked repository, last session.
- **FR-019 Notes.** Lightweight Markdown (decisions, architecture, blockers, details, handoff notes). Rendered through a sanitizer. No full document editor.

### EPIC 05 — Sprints

- **FR-020 CRUD.** Create, edit goals and dates, start, complete, cancel planned sprints, view history.
- **FR-021 Overview.** Goal, dates, totals, completed, remaining, blocked, completion % (completed ÷ total; empty sprints handled without error).
- **FR-022 Retrospective.** At completion: went well, went wrong, improve, carry-over tasks.

### EPIC 06 — Tasks

- **FR-023 CRUD.** Create, edit, delete (soft), duplicate, change status/priority, assign sprint, due date, labels, search and filter.
- **FR-024 List view (default).** Group by status or priority; sort by priority, creation or due date; filter by sprint, status, type; inline status updates; keyboard navigation.
- **FR-025 Kanban.** Columns Todo, In Progress, Blocked, Done; drag and drop; order preserved; shows priority, type and sprint. Same underlying data as List.
- **FR-026 Phase separate from status.**

### EPIC 07 — Sessions

- **FR-027 Start.** Manual; tied to workspace, active project, optional task, start timestamp.
- **FR-028 Stop.** Manual; optional summary (accomplished, files changed, problems, next action, related tasks).
- **FR-029 Simultaneous.** One running session per workspace; many workspaces at once. Enforced in the database.
- **FR-030 Accurate time.** Frontend intervals are never the source of truth. Duration is computed from persisted UTC timestamps. Timers are reconstructed on restart.
- **FR-031 History.** Date, workspace, project, task, duration, summary; filter by date range, workspace, project.
- **FR-032 Statistics.** Today, week, per workspace, per project, completed count. Overlaps reported per workspace.

### EPIC 08 — Git (read-only)

- **FR-033 Link repository.** Select a folder, validate it is a Git repo, store canonical path.
- **FR-034 Status.** Branch, commit, latest message and date, modified/added/deleted/untracked/staged files, ahead/behind (reflects last fetch only, since the app never fetches). Parse `git status --porcelain=v2 --branch`, `git log -1 --format=...`. Handle detached HEAD, no commits, worktrees, unusual filenames.
- **FR-035 Refresh.** Manual, on project open, optional periodic while visible. No aggressive polling.
- **FR-036 Open editor.** VS Code or a custom executable path chosen explicitly by the user. Safe argument vectors only.
- **FR-037 Security.** Never commit, push, pull, reset, checkout, delete branches or modify files. Run Git with hardened flags (`GIT_OPTIONAL_LOCKS=0`, `-c core.fsmonitor=false`, minimal environment, no hooks).

### EPIC 09 — Dashboard

- **FR-038 Overview.** Workspace count, available and exhausted quotas, active sessions, active projects, today's tracked time.
- **FR-039 Workspace cards.** Logo, name, Chrome profile, quota status, countdown, active project, sprint, session timer, actions.
- **FR-040 Active sessions.** Stop, open project or workspace, elapsed time.
- **FR-041 Project overview.** Active projects, sprint, completion, pending and blocked tasks.

### EPIC 10 — Quick Capture

- **FR-042 Window.** Default shortcut `Ctrl + Alt + Space` (configurable). Small independent window: title, workspace, project, priority, optional due date.
- **FR-043 Defaults.** Remember last workspace, project, priority.
- **FR-044 Quick notes.** Notes associated with workspace and project.
- **FR-045 Behaviour.** Save without opening the dashboard, validate, show feedback, preserve input on failure, close on success.

### EPIC 11 — Command palette and shortcuts

- **FR-046 Palette.** `Ctrl + K`. Actions: open dashboard, profiles, projects, sessions; create project, task; start/stop session; open Chrome profile; switch project; refresh Git; open settings.
- **FR-047 In-app shortcuts.**

| Shortcut | Action |
|---|---|
| Ctrl + K | Command palette |
| Ctrl + 1 to 5 | Dashboard, Profiles, Projects, Sessions, Activity |
| Ctrl + N | New task |
| Ctrl + Shift + N | New project |
| Ctrl + Shift + S | Start/stop session (in-app only) |
| Ctrl + , | Settings |
| Esc | Close dialog or palette |

- **FR-048 Customization.** Global shortcuts are customizable. Collisions and registration failures are reported gracefully. Global shortcuts work while minimized where Windows permits.

### EPIC 12 — Tray and notifications

- **FR-049** Closing the window hides it. **FR-050** Tray menu: dashboard, active sessions, Chrome profiles, Quick Capture, notifications, exit.
- **FR-051 Background.** Timers, reminders, backups and light monitoring keep running while minimized.
- **FR-052 Exit.** Only explicit Exit terminates; running session timestamps are preserved.
- **FR-053 Notifications.** Native Windows notifications, tested in the installed build, not only in development.

### EPIC 13 — Settings

- **FR-054 General:** theme, language (English only for the MVP, DEC-013; no language selector is shown), startup, close-to-tray, defaults, date/time format, week start, time zone.
- **FR-055 Chrome:** executable, user data directory, refresh, mapping.
- **FR-056 Notifications:** enable, per provider, reset reminders, backup, session.
- **FR-057 Git:** executable, editor, refresh interval.
- **FR-058 Backup:** enabled, folder, frequency, retention, last success, history.

### EPIC 14 — Database and backup

- **FR-059 SQLite.** Foreign keys, migrations, transactions, indexed FKs, safe connections, schema version tracking, WAL. See `DATABASE.md`.
- **FR-060 Backups.** Daily by default, keep 30, configurable destination, manual option. Use the SQLite Online Backup API then `integrity_check` on the copy. Never copy a live file blindly.
- **FR-061 Restore.** Validate integrity, create safety backup, verify schema compatibility (newer-than-app schemas are refused), replace safely, reinitialize connections, reconstruct sessions and timers.
- **FR-062 Import/export.** Full export and import, validation, clear errors, never overwrite without confirmation. Imported settings are untrusted; path-bearing values require re-confirmation.

### EPIC 15 — Added in v1.1

- **FR-063 Diagnostics page.** Chrome path, native host registration status, extension connection per workspace, last event, DB schema version, backup status, versions, log export.
- **FR-064 Onboarding.** First-run wizard: detect Chrome, assign workspaces, optional extension setup, setup health check.
- **FR-065 Handoff context.** "Copy handoff context" button: templated text (project, phase, sprint, last session's next action, open tasks, recent commits). No AI involved.
- **FR-066 Activity feed.** Events logged: session start/stop, task status changes, sprint start/complete, project switch, quota changes, backups. Retention default 180 days.
- **FR-067 Conversation URL.** Optional manually pasted URL on sessions and tasks.
- **FR-068 Logging.** Structured local logs with rotation and export. No telemetry unless a future opt-in is specified.
- **FR-069 Updates policy.** MVP ships without auto-update; the installer handles upgrades, including native host binary replacement and registry path updates. Protocol version mismatch between extension and host shows an update prompt. Decision recorded in DEC-014.

---

## 6. Non-functional requirements

| ID | Requirement | Target |
|---|---|---|
| NFR-001 | Cold startup | Under 3 s on a typical PC |
| | UI transitions | Under 200 ms |
| | Command palette | Near-instant |
| | SQLite reads | Responsive at 10,000+ tasks |
| | Memory idle | Under 150 MB, measured as the **sum of the app's process tree** including WebView2 children. Quick Capture window created lazily or pre-warmed (decided in DEC-009) |
| | Idle CPU | Near zero excluding light monitoring |
| NFR-002 | Lightweight | No Node backend, Docker, cloud DB, or heavy component libraries; avoid unnecessary polling |
| NFR-003 | Reliability | Persist sessions; recover from crash, sleep/resume, Chrome closed, extension disconnect, missing repo, migration failure |
| NFR-004 | Security | See `SECURITY.md` |
| NFR-005 | Offline | Dashboard, projects, sprints, tasks, sessions, local Git, manual quota, backup and restore all work offline |
| NFR-006 | Accessibility | Visible focus, keyboard reachability, sufficient contrast in both themes, respects reduced-motion |
| NFR-007 | Privacy | No telemetry; backups protected as personal data; default backup location inside the user profile |

Targets are engineering goals, not hardware-independent guarantees.

---

## 7. Technology (summary; detail in `ARCHITECTURE.md`)

Tauri 2, Rust, React 19, Vite, TypeScript strict, Tailwind CSS, Lucide, React Router, Zustand, TanStack Query where useful, React Hook Form, Zod, SQLite (SQLx or rusqlite, DEC-004), SQL migrations, Manifest V3 extension, Vitest, Vitest Browser Mode, Playwright, Rust tests, pnpm workspaces.

Rules: no Next.js in the desktop app, no Electron, no Express/NestJS, no Prisma, prefer native Rust for OS functionality, keep React independent from Tauri APIs through service interfaces, use official Tauri plugins.

---

## 8. UI/UX

Direction: Linear-like minimal elegance, Raycast-like keyboard focus. Dark by default, light optional, neutral backgrounds, subtle borders, compact spacing, minimal shadows, Lucide icons. No copied branding.

Navigation:

```text
WORKSPACE   Overview · Profiles · Projects · Sessions · Activity
MANAGE      Tasks (cross-project view) · Quota History
SYSTEM      Diagnostics · Settings
```

- Dashboard: statistics, workspace cards, active sessions, active projects, upcoming resets, recent activity.
- Workspace detail tabs: Overview, Projects, Quota History, Sessions, Settings.
- Project detail tabs: Overview, Tasks, Sprints, Git, Notes, Sessions.
- Every page has an empty state with a direct action.
- Compact window support: collapsible sidebar, horizontally scrollable tables, small-screen dialogs.

---

## 9. Edge cases to handle

**Chrome:** not installed; custom paths; running already; metadata changes; deleted profile; extension disabled or disconnected; identical display names.
**Quota:** markup drift; missing message; false positives; multiple windows; unknown or relative reset; manual correction; extension disconnected during exhaustion; desktop app not running (events queued in the extension).
**Sessions:** reboot, crash, sleep, second session in same workspace, project archived, task deleted, DST, clock changes.
**Git:** missing Git or repo, corruption, very large repos, detached HEAD, no commits, unusual filenames, unavailable remote, worktrees, malicious local config.
**Database:** migration failure, backup folder unavailable, disk full, corrupt backup, restore of older or newer schema, locked database.

---

## 10. MVP acceptance checklist

**A. Chrome setup:** install; detect profiles; assign six workspaces; open each profile; login sessions preserved.
**B. Projects:** several projects in one workspace; independent projects elsewhere; switch active project; sprints; tasks; List and Kanban; progress survives restart.
**C. Sessions:** three simultaneous timers; minimize; wait; reopen with accurate elapsed time; stop independently; save summaries.
**D. Git:** link repo; branch; latest commit; uncommitted changes; open in VS Code; repository byte-for-byte unchanged (verified by before/after comparison including index).
**E. Quota:** manual mark exhausted/available, set reset, countdown, notifications. If Spike 0 passed: install and pair extension, detect an event for a validated provider, event stored, correct status, countdown only when justified, offline queue flushes.
**F. Quick Capture:** minimized app; global shortcut; create task; save; appears in project.
**G. Reliability:** tray; close Chrome; restart Windows; recovery prompt and correct session time; backup verified; restore verified; data integrity intact.

## 11. Success metrics

| Metric | Target |
|---|---|
| Profiles discovered | All accessible profiles |
| Session recovery | 100% of valid persisted running sessions |
| Persistence | No silent data loss |
| Quota detection | Measured per provider with false-positive tracking; no universal accuracy claim |
| Startup | Under 3 s |
| Idle resources | Minimal, per NFR-001 |
| Backup integrity | Every backup validated |
| Offline | Core workflows fully functional |

## 12. Final decisions

| Decision | Selected |
|---|---|
| Platform | Windows 11 |
| Framework | Tauri 2, React 19, Vite, TypeScript + Rust |
| Styling | Tailwind CSS |
| Database | SQLite, desktop process sole writer |
| Extension | Manifest V3, Native Messaging per-user registration |
| Projects | Many per workspace, one active |
| Tasks | List (default) plus Kanban |
| Sessions | Manual, simultaneous across workspaces, one per workspace |
| Git | Read-only |
| Quota | Manual-first, automatic where validated |
| Backups | Daily, configurable folder, keep 30 |
| Cloud / AI keys | None / not required |

## 13. Post-MVP

- **Phase 2 Productivity:** advanced statistics, weekly reports, calendar, dependencies, recurring tasks, sprint reports, templates.
- **Phase 3 Git:** commits, branches, GitHub, PRs, issue sync, per-session snapshots.
- **Phase 4 AI:** optional AI summaries and handoff notes, more adapters. Never requires an API key for core features.
- **Phase 5 Desktop:** customizable dashboard, global search, portable mode, other browsers, encrypted backups.

## 14. Official references

Tauri 2 (v2.tauri.app), Tauri plugins, global-shortcut, notification, React, Vite, Chrome Manifest V3, content scripts, Native Messaging (developer.chrome.com/docs/extensions/develop/concepts/native-messaging), SQLite and SQLite Backup, git-status, Playwright, Vitest.

## 15. Instructions for coding agents

See `SPRINTS.md` §Agent rules. Summary: read the story and acceptance criteria; inspect existing code; plan; implement in small increments; write tests; run type, Rust and integration checks; update docs; mark Done only after verifying every acceptance criterion. No invented APIs, no assumed quota information, no assumed Chrome metadata, no assumed Git, no untested "complete" claims. **Build incrementally; never generate the entire application in one shot.**
