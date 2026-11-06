# Roadmap

## 1. Milestones

| Milestone | After sprint | What you can do |
|---|---|---|
| M0 Walking skeleton | 1 | App launches; database, migrations and invariants proven |
| M1 Risk retired | 1.5 | Native Messaging feasibility known; scope for extension decided |
| M2 Workspaces | 3 | Chrome profiles launch as workspaces with independent projects |
| M3 Plan and protect | 4B | Full sprint and task workflow, List and Kanban, backup and restore |
| M4 Track time | 5 | Reliable simultaneous sessions with recovery |
| M5 Code context | 6 | Read-only Git on every project |
| M6 Daily driver (alpha) | 7A | Manual quota tracking, tray, notifications. **Usable every day from here** |
| M7 Automation | 7C | Optional automatic detection for validated providers |
| M8 Complete desktop tool | 8 | Palette, global shortcuts, Quick Capture, full dashboard |
| M9 Release 1.0 | 9 | Installer, docs, security review, performance verified |

Dogfood from M6: use the app to manage its own remaining sprints.

## 2. Key decisions gating the roadmap

| Gate | When | Outcomes |
|---|---|---|
| Spike 0 exit | End of Sprint 1.5 | Full extension, reduced extension, or manual-only quota |
| Velocity recalibration | End of Sprint 1 | Re-plan remaining sprints against real throughput |
| Provider acceptance | Sprint 7C | Per provider: ships or documented unsupported |
| Signing decision | Before Sprint 9 | Sign, or document SmartScreen warnings |

## 3. Risk register

| Risk | Likelihood | Impact | Mitigation | Owner |
|---|---|---|---|---|
| Provider markup drift breaks detection | High | Medium | Manual-first design, per-provider adapters, near-miss fixtures, optional remote configuration data only (never remote code), unsupported state is acceptable | Developer |
| Extension ID unstable across installs | Medium | High | Pin manifest key in Sprint 0; verify in Spike 0 | Developer |
| Native host registration fails on installer paths | Medium | High | HKCU registration, clean-VM test in Spike 0 and Sprint 9 | Developer |
| WebView2 memory exceeds target | Medium | Low | Measure process tree; lazy or pre-warmed Quick Capture decision; adjust the target honestly | Developer |
| SmartScreen or antivirus flags unsigned binaries | Medium | Medium | Scan in Spike 0; signing decision before release | Developer |
| Global shortcut collisions | Medium | Low | Non-conflicting defaults, user configuration, failure messages | Developer |
| Time tracking wrong after sleep, crash or clock change | Medium | High | Timestamp engine, heartbeat, recovery prompt, fake-clock tests | Developer |
| Scope creep (Git write, cloud, AI) | Medium | Medium | Out-of-scope list in PRD; change requests go through `DECISIONS.md` | Developer |
| Capacity exceeded | High | Medium | Deferral order in `SPRINTS.md` | Developer |
| Imported backup used as an attack vector | Low | High | Untrusted imports, path re-confirmation | Developer |

## 4. Post-MVP phases

Not scheduled and must not delay the MVP.

- **Phase 2 Productivity:** advanced statistics, weekly reports, calendar view, time estimates, task dependencies, recurring tasks, sprint reports, project and workspace templates.
- **Phase 3 Git workflows:** commit creation, branch management, GitHub integration, pull request tracking, issue sync, per-session snapshots, automatic context generation.
- **Phase 4 AI productivity:** optional AI summaries and handoff notes, conversation URL tracking beyond manual, provider usage statistics, more adapters. Optional; never requires an API key for core functionality.
- **Phase 5 Desktop:** customizable dashboard, global search, portable mode, other browsers, encrypted backups.
