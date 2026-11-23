# Windows checkpoint

Everything so far was built and verified on Linux (DEC-024). This is the one Windows run that closes the stories marked **In Review**. Allow about 45 minutes. Spike 0 (US-0151) is a separate session afterwards (DEC-026).

## 1. Prerequisites

- Windows 11, Google Chrome with **at least two profiles** (ideally two with the same name), signed in to something
- Node.js 20 or newer, pnpm 9 (`corepack enable`, then `corepack prepare pnpm@9.15.9 --activate`)
- Rust (rustup, MSVC toolchain) and Visual Studio Build Tools with the C++ workload
- Git

Clone the repository first:

```powershell
git clone https://github.com/blackandwhite26/ai-workspace-manager.git
cd ai-workspace-manager
```

## 2. Automated checks (copy the output of each)

```powershell
pnpm install
pnpm icons          # generates the app icons from icon-source.svg (they are not committed)
pnpm check          # format, lint, types, build, tests, extension ID
pnpm rust:lint      # rustfmt and clippy
pnpm rust:test      # Rust tests (paths and process launching run on Windows for the first time)
```

Optional but valuable: push the repository to GitHub and confirm the `CI` workflow is green (it runs on `windows-latest`).

## 3. Run the app with sample data

```powershell
$env:AWM_SEED_DEV = "1"
pnpm app:dev
```

Sample data is only inserted into an empty database. To start over, close the app and delete `%APPDATA%\com.aiworkspacemanager.desktop`. Logs are in `%APPDATA%\com.aiworkspacemanager.desktop\logs\awm.log`.

## 4. Manual checklist

Mark each line pass, fail or n/a and note anything odd (screenshots help).

**Shell (US-0002, US-0003)**
- [ ] Window opens at a sensible size; footer shows `v0.0.0 · DB v6`
- [ ] Sidebar collapses and expands; theme toggle switches dark and light; text is readable in both
- [ ] Keyboard: Tab reaches every control with a visible focus ring

**Profiles (US-0204, US-0205, US-0206)** (restart without sample data for the real test)
- [ ] Your real Chrome profiles are listed with the right names; two profiles with the same name show their folder names
- [ ] "Open Chrome" opens the chosen profile and **you are still signed in**; it works with Chrome already running and with Chrome closed
- [ ] Register a profile (provider, name), edit it, search and filter
- [ ] If Chrome is in a non-standard place, "Chrome location" fixes it

**Projects (US-0302, US-0304)**
- [ ] Create, edit, pause, complete, archive, restore, delete (with confirmation)
- [ ] The first project becomes active; "Set active" switches it; the choice survives closing and reopening the app

**Project detail (US-0303, US-0305, US-0306, US-0306b)**
- [ ] Overview cards, History tab, Notes tab (add, edit, delete)
- [ ] A note containing `<script>alert(1)</script>` and a link shows as text and nothing runs or navigates
- [ ] "Copy handoff context" says it copied; paste into Notepad and read it. If WebView2 refuses, a text box appears instead (note which)

**Workspace detail (US-0301)**
- [ ] Open from "View workspace" on the Profiles page; enable, disable, edit; archive asks for confirmation and the profile can be registered again afterwards

## 5. Production build

```powershell
pnpm app:build
```

- [ ] A Windows installer is produced (under `target\release\bundle\nsis`)
- [ ] It installs without administrator rights, launches from the Start menu, shows the same data directory, and uninstalls cleanly
- [ ] Note any SmartScreen or antivirus warning (feeds DEC-012, code signing)

## 6. What to send back

Paste the output of section 2, the checklist with pass/fail marks, and anything that looked wrong. I will fix what failed, mark the stories Done, and then we plan Spike 0 and Sprint 4.

## Results (2026-11-22, Windows 11)

Everything passed. 12 stories moved from In Review to Done.

| Check | Result |
|---|---|
| `pnpm install --frozen-lockfile` | Passed (296 packages, 3 min 17 s on a cold cache) |
| `pnpm icons` | Passed |
| `pnpm check` | Passed: format, lint, types, build, 104 tests, extension ID |
| `pnpm rust:lint` | Passed: rustfmt and clippy with warnings denied (4 min 22 s cold) |
| `pnpm rust:test` | Passed: 140 tests, the same count as on Linux |
| Manual checklist (shell, Profiles, Projects, project detail, workspace detail) | All items passed, including real Chrome profiles, staying signed in, and the clipboard |
| `pnpm app:build` | NSIS installer built (2.87 MiB); installs without administrator rights, launches, uses the same data folder, uninstalls cleanly; no antivirus or SmartScreen warning |

Observations from the logs, none blocking:

- Tauri warned that the identifier ended in `.app`; fixed (DEC-032).
- The UI builds to a single 596 KB chunk (180 KB gzip); noted in US-0906.
- Vitest reported that creating the jsdom environment 10 times takes about 41% of test time; the suite runs in 27 s, so no action.
