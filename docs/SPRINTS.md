# Sprints

Live progress tracker plus the sprint plan. Update this file at the end of every working session.

## Current sprint

```md
Sprint: 1 complete; Sprint 0 closing; Sprint 2 next
Status: In Progress
Start: 2026-11-06

## Completed
- [x] Sprint 1 (Database and core domain): US-0101 to US-0107 all Done (Linux-verified)
- [x] US-0001 monorepo, US-0010 English only (DEC-013)
- [x] Layers: repository, service, command, services layer in the UI, typed errors, shared validation contract, logging, dev fixtures
- [x] Real app run: seeded database and log file verified
- [x] 112 tests passing (45 TypeScript, 67 Rust), clippy clean

## In Review
- [ ] US-0002 Configure Tauri (runs on Linux; production build and Windows at the checkpoint)
- [ ] US-0003 Application shell (seen on Linux; Windows look at the checkpoint)

## In Progress
- [ ] US-0005 Testing infrastructure (browser mode and Playwright still to do; CI not yet run on GitHub)

## Pending
- [ ] Sprint 2: Chrome discovery, profile parsing, registration, launching, Profiles page
- [ ] Sprint 3: workspaces and projects
- [ ] US-0004 Reusable UI components (P1)
- [ ] US-0151 Spike 0 (deferred to the Windows checkpoint, DEC-026)

## Blockers
- None. Windows checks and Spike 0 are deferred by decision (DEC-024, DEC-026)

## Decisions
- Tauri 2, React 19, SQLite via rusqlite, desktop process sole DB writer
- Manual-first quota; extension gated by Spike 0 (now run at the Windows checkpoint)
- TypeScript pinned to 6.x (DEC-021); English only (DEC-013)
```

## Planning assumptions

| Item | Assumption |
|---|---|
| Team | One developer with an AI coding assistant |
| Sprint length | Two weeks |
| Planning capacity | About 35 points per sprint, recalibrated after Sprint 1 using actual velocity |
| Total backlog | 427 points over 14 sprints. At 35 points per sprint this is about 12 to 13 sprints, so the plan is already near capacity; protect P1 items first when cutting |

## Sprint plan

| Order | Sprint | Theme | Points | Exit criteria |
|---|---|---|---|---|
| 1 | 0 | Foundation | 30 | App launches on Windows; structure ready; extension ID pinned |
| 2 | 1 | Database | 34 | Entities persist; every invariant enforced and tested |
| 3 | 1.5 | Spike 0 | 8 | Exit gate decision recorded |
| 4 | 2 | Chrome | 31 | Profiles discovered, assigned and launched; logins preserved |
| 5 | 3 | Workspaces and projects | 33 | Independent projects per workspace |
| 6 | 4A | Planning core | 35 | Backlog and sprint managed in List view |
| 7 | 4B | Kanban and data safety | 34 | Kanban works; backup and restore verified |
| 8 | 5 | Sessions | 39 | Sessions survive restart; simultaneous timers |
| 9 | 6 | Git | 32 | Accurate read-only Git status; repo unchanged |
| 10 | 7A | Manual quota and background | 28 | Manual quota usable; tray, notifications, background runtime |
| 11 | 7B | Extension foundation | 32 | Host, IPC, pairing, offline queue working |
| 12 | 7C | Provider detection | 31 | One provider end to end, or manual-only declared |
| 13 | 8 | Desktop experience | 32 | Palette, shortcuts, Quick Capture, dashboard |
| 14 | 9 | Release | 28 | Clean install, use, backup, restore on fresh Windows |

Sprints 5 (39 points) and 4A/4B (35, 34) are at or above capacity. If velocity is below plan, defer in this order: US-0507 stats, US-0507b activity feed, US-0403c labels, US-0306b handoff copy, US-0706, US-0707, US-0905.

If Spike 0 fails, Sprints 7B and 7C shrink to the reduced scope in the exit gate and the freed capacity moves to P1 stories.

## Story status rules

- Move a story to In Review only when code, tests and docs are in place.
- Move to Done only after every acceptance criterion is verified by test or documented manual check.
- Record blockers the same day.

## Agent rules (Claude Code, Codex, Cursor, OpenCode)

### Source of truth

`docs/PRD.md`, `ARCHITECTURE.md`, `DATABASE.md`, `SECURITY.md`, `TESTING.md`, `BACKLOG.md`, `SPRINTS.md`, `ROADMAP.md`, `TRACEABILITY.md`, `DECISIONS.md`. Never silently change requirements. If a limitation forces a change: explain it, present the recommended alternative, record it in `DECISIONS.md`, update the PRD and the affected stories.

### Workflow per story

1. Read the story and acceptance criteria.
2. Inspect existing code and affected modules.
3. Check dependencies.
4. Propose a short implementation plan.
5. Implement in small increments (one testable increment per task).
6. Write tests first or alongside.
7. Run type checks, Rust checks and affected integration tests.
8. Update documentation and traceability.
9. Mark complete only after verification.

Work hierarchy: Sprint → Epic → Story → Implementation task. Never implement an entire sprint in one operation.

### No speculative implementation

Do not invent APIs. Do not assume a provider exposes quota information, Chrome metadata is present, Native Messaging works without registration, Git exists, or notifications work in development mode. Do not mark untested work complete. If information is missing, read the official documentation and the existing code.

### Dependencies

Before adding a package, verify it supports the stack, check maintenance, prefer platform capabilities, avoid duplicates, and explain why it is needed.

### Implementation order guardrail

Do not start visual polish while domain rules and persistence are missing. Follow the sprint order in this file.
