# AI Workspace Manager — Documentation

Read in this order before starting Sprint 0.

| File | Purpose |
|---|---|
| `PRD.md` | Product requirements v1.1 (authoritative) |
| `ARCHITECTURE.md` | System design, process model, layers |
| `DATABASE.md` | Schema v2 with constraints and triggers |
| `SECURITY.md` | Threat model and review checklist |
| `TESTING.md` | Test layers, required tests, manual checklist |
| `EXTENSION.md` | Extension and native host design (provisional until Spike 0) |
| `SPIKE-0.md` | Five-day plan to retire Native Messaging risk |
| `BACKLOG.md` | All stories with points, dependencies, acceptance criteria |
| `SPRINTS.md` | Sprint plan, live progress tracker, agent rules |
| `ROADMAP.md` | Milestones, gates, risk register, post-MVP |
| `TRACEABILITY.md` | Feature → requirement → story → verification |
| `DECISIONS.md` | Decision log (open items marked) |
| `WINDOWS-CHECKPOINT.md` | The one Windows run that closes the In Review stories |

## Open decisions to settle first

1. DEC-004: SQLx versus rusqlite (US-0101, Sprint 1).
2. DEC-008 and DEC-020: confirm the manual-first quota stance and the 14-sprint plan.

## First steps for Sprint 0

1. Copy this folder to `docs/` in the repository.
2. Start US-0001 (monorepo, including the pinned extension key).
3. Work one story at a time, following the agent rules in `SPRINTS.md`.
