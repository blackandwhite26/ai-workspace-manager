# Testing

## 1. Layers

| Layer | Tooling | Scope |
|---|---|---|
| Rust unit | `cargo test` | Domain services, parsers, time engine, stats |
| Rust integration | `cargo test` with temp SQLite | Repositories, migrations, constraints, backup and restore |
| TypeScript unit | Vitest | Validation, utilities, stores |
| Component | Vitest Browser Mode | UI components and views with fake services |
| End to end | Playwright | Navigation, task flows, Quick Capture, keyboard flows |
| Protocol | Rust plus extension harness | Native Messaging messages, IPC handshake, queue flush |
| Manual installed-build | Checklist below | Notifications, tray, startup, registry, SmartScreen |

CI runs lint, type-check, Rust build and clippy, unit, component and integration tests, and reports coverage. E2E runs on Windows runners where feasible.

## 2. Required tests by feature

| Feature | Tests |
|---|---|
| Chrome profile parser | Fixture `Local State` files: normal, malformed, missing, duplicates, deleted profiles |
| Chrome launcher | Fake process runner; invalid profile name rejected |
| Database | Migration up on empty and populated fixtures; failure injection; every invariant has a negative test (US-0106) |
| Sprints and tasks | Domain tests for one active sprint, cross-project sprint, completion with carry-over, empty sprint percentage |
| Kanban | Drag and drop, reorder persistence, drag cancel |
| Sessions | Fake clock: sleep and resume, crash recovery, both recovery choices, clock going backward, second-session rejection, restart reconstruction |
| Statistics | Midnight split, DST spring-forward and fall-back, week start, overlapping workspaces |
| Git | Porcelain v2 fixtures: clean, modified, staged, untracked, renamed, unusual filenames, detached HEAD, no commits, worktree; hostile config; before/after repository comparison |
| Quota | State machine tests; reset origin labelling; no countdown when unknown; late reminder and stale reminder after resume |
| Detection | Per-provider HTML fixtures: true positives, normal pages, near-miss pages mentioning limits |
| Native Messaging | Schema validation, oversize and flood rejection, version mismatch, unauthenticated pipe client, six concurrent hosts, queue flush exactly once |
| Backup | Integrity check, corrupt backup, disk full, missing folder, restore round trip, newer-schema refusal, interruption safety |
| Import | Malicious path settings, incompatible versions |
| Quick Capture | E2E: minimized app, shortcut, save, task appears; failed save preserves input |
| Notes | Markdown sanitizer XSS cases |

## 2b. Visual check on Linux (authoring environment)

Used before the Windows checkpoint. Requires Tauri's Linux libraries, `xvfb`, `imagemagick` and `xdotool`.

```bash
cd apps/desktop && pnpm exec vite --port 1420 --strictPort &     # debug builds load devUrl
Xvfb :99 -screen 0 1400x900x24 &
export DISPLAY=:99 WEBKIT_DISABLE_COMPOSITING_MODE=1 LIBGL_ALWAYS_SOFTWARE=1
cargo build -p awm-desktop && ./target/debug/awm-desktop &
import -window root shot.png          # screenshot; xdotool can click buttons
```

To exercise Chrome discovery and launching without Chrome, point `LOCALAPPDATA` at a fixture:
`$LOCALAPPDATA/Google/Chrome/Application/chrome.exe` (an executable script that records its arguments) and
`$LOCALAPPDATA/Google/Chrome/User Data/Local State` plus one directory per profile. Add `AWM_SEED_DEV=1` to get registered workspaces.

Linux uses WebKitGTK; Windows uses WebView2, so Windows still needs its own look (DEC-024).

## 3. Manual installed-build checklist

Run on a clean Windows 11 VM for every release candidate.

- [ ] Install without elevation; app starts
- [ ] Native host registered under HKCU; uninstall removes it
- [ ] Notifications appear (quota, reminder, backup failure)
- [ ] Tray menu and close-to-tray; explicit exit only
- [ ] Windows restart with running sessions shows the recovery prompt
- [ ] Global shortcut works when minimized; collision shows feedback
- [ ] Chrome profile launch keeps login sessions
- [ ] Extension pairing and event delivery (if shipped)
- [ ] Backup, restore, and database preserved on upgrade and uninstall

## 4. Performance benchmarks (US-0906)

Startup time; idle memory as the sum of the process tree including WebView2 children; idle CPU; dashboard navigation latency; 10,000-task list responsiveness; background monitoring overhead. Record hardware and results in this file.

## 5. Quota detection quality

Measured per provider with a labelled sample set. Track precision, recall and false positives. Never publish a universal accuracy number.

## 6. Done criteria for tests

A story is not Done without tests for each acceptance criterion that can be automated, and a documented manual check for the rest.
