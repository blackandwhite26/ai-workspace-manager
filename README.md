# AI Workspace Manager

Local-first Windows desktop app for managing multiple AI workspaces (Chrome profile plus AI account), projects, sprints, tasks, work sessions, read-only Git status and quota tracking.

Repository: https://github.com/blackandwhite26/ai-workspace-manager (private). Start with [`docs/README.md`](docs/README.md). Live status: open [`docs/progress.html`](docs/progress.html) in a browser.

## Layout

```text
apps/desktop       React UI and the Tauri shell (src-tauri)
apps/extension     Manifest V3 companion, pinned extension key
apps/native-host   Rust native messaging host (stub)
crates/awm-core    Rust domain logic and SQLite persistence (migrations, tests)
packages/shared-types
docs/              PRD, backlog, architecture, database, security, testing, progress
scripts/           extension-id.mjs, update-progress.mjs
```

## Prerequisites (Windows 11)

- Node.js 20 or newer
- pnpm 9 (`corepack enable` then `corepack prepare pnpm@9.15.9 --activate`)
- Rust (rustup, MSVC toolchain) and Visual Studio Build Tools with the C++ workload
- WebView2 runtime (included with Windows 11)

## Commands

```bash
pnpm install
pnpm icons          # generates the app icons (needed once, before any Rust build on Windows)
pnpm check          # format, lint, typecheck, build, extension ID
pnpm test           # Vitest
pnpm test:coverage  # Vitest with coverage
pnpm rust:check     # cargo check --workspace
pnpm rust:test      # cargo test --workspace
pnpm rust:lint      # rustfmt and clippy
pnpm progress       # regenerate docs/progress.html
```

## Development data and logs

- `AWM_SEED_DEV=1` with a debug build fills an empty database with sample data (six workspaces, projects, tasks, sessions). It refuses to touch a database that already has workspaces.
- `AWM_LOG=debug` raises the log level. Logs rotate (1 MB x 5) in `<app data>/com.aiworkspacemanager.desktop/logs/awm.log`.
- Application data lives in the per-user app data directory (on Windows under `%APPDATA%`), never next to the executable.

## Notes

- TypeScript is pinned to 6.x until typescript-eslint supports 7 (DEC-021).
- The extension ID is derived from the manifest `key`: `pnpm verify:extension-id`.
