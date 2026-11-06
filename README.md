# AI Workspace Manager

Local-first Windows desktop app for managing multiple AI workspaces (Chrome profile plus AI account), projects, sprints, tasks, work sessions, read-only Git status and quota tracking.

Start with [`docs/README.md`](docs/README.md). Live status: open [`docs/progress.html`](docs/progress.html) in a browser.

## Layout

```text
apps/desktop       Vite + React skeleton (Tauri added in US-0002)
apps/extension     Manifest V3 companion, pinned extension key
apps/native-host   Rust native messaging host (stub)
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
pnpm check          # format, lint, typecheck, build, extension ID
pnpm test           # Vitest
pnpm test:coverage  # Vitest with coverage
pnpm rust:check     # cargo check on the native host
pnpm rust:test      # cargo test on the native host
pnpm progress       # regenerate docs/progress.html
```

## Notes

- TypeScript is pinned to 6.x until typescript-eslint supports 7 (DEC-021).
- The extension ID is derived from the manifest `key`: `pnpm verify:extension-id`.
