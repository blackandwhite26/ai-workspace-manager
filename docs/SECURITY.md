# Security

Threat model and checklist for the MVP. Reviewed formally in US-0907; applied from Sprint 0.

## 1. Assets

Local database (projects, notes, sessions, quota history), backup files, Chrome profile metadata, repository paths. The app holds **no** credentials, cookies, passwords, AI tokens or conversation text, and must keep it that way.

## 2. Trust boundaries

| Source | Trust | Handling |
|---|---|---|
| React UI | Semi-trusted | Commands validate all arguments again in Rust |
| Extension messages | Untrusted | Schema validation, size and rate limits |
| Native host process | Untrusted | Any local process can start the exe; authenticate to the desktop |
| Chrome `Local State` and profile data | Untrusted | Parse defensively; strict profile-name pattern |
| Git output and repository config | Untrusted | Hardened invocation, porcelain parsing |
| Imported backups and settings | Untrusted | Validate, mark `imported_unconfirmed`, re-confirm paths |
| Markdown notes | Untrusted | Sanitized rendering only |

## 3. Requirements

### Process execution
- Never build shell command strings. Use argument vectors.
- Chrome: executable from discovery or user choice; `--profile-directory` validated against `Default`, `Guest Profile` or `Profile N`.
- Editor: custom executable is a deliberate user choice made in Settings; never accepted from extension messages or imports.
- Never accept commands or file paths from the extension.

### Git
- `GIT_OPTIONAL_LOCKS=0`, `-c core.fsmonitor=false`, no hooks, minimal environment, timeout and output cap.
- Read-only: no commit, push, pull, reset, checkout, branch deletion, or file modification.
- Test proves the repository (including the index) is unchanged after status refreshes, including with a hostile local config fixture.

### Extension and native messaging
- Manifest V3; permissions: `nativeMessaging`, `storage`, `activeTab` only if needed, explicit host permissions for supported sites only.
- Host manifest `allowed_origins` contains only the pinned extension ID.
- Closed message-type enum, versioned protocol, 64 KB limit, per-install rate limiting.
- Named pipe: current-user ACL plus per-install secret. No localhost TCP.
- Pairing codes: hashed storage, 10-minute expiry, 5-attempt lockout.
- The extension never reads or sends conversation content, cookies, tokens or passwords.

### Tauri
- Capabilities deny by default; grant per window. No wildcard shell execution. Scoped filesystem access.
- Strict Content Security Policy (applied: scripts and styles `self` only in production; the relaxed policy applies to the Vite dev server only). No remote content in the webview.
- Markdown sanitized before rendering, so notes cannot become an XSS-to-native path.

### Data
- Backups are personal data. Default location inside the user profile. Document that notes may be sensitive; encryption is Phase 5.
- Backup and restore verify integrity; restore refuses newer schemas.
- Logs never contain secrets or conversation text.
- No telemetry, no network calls except what the user triggers (opening Chrome or the editor).

### Installer
- Per-user registration, no elevation.
- Uninstall removes registry key and host manifest, keeps the database by default.
- Signing decision recorded (DEC-012); unsigned builds document SmartScreen behaviour.

## 4. Review checklist (US-0907)

- [ ] Tauri capabilities reviewed and minimal
- [ ] CSP set; no remote content
- [ ] Extension permissions minimal
- [ ] Native host validates schema, size, rate; authenticates to desktop
- [ ] Pipe ACL verified with a second local user or process
- [ ] All process launches use argument vectors; no shell
- [ ] Profile-name and path validation tests pass
- [ ] Git hardening test passes
- [ ] Imported settings cannot set executable or repository paths without confirmation
- [ ] Markdown sanitizer tests pass
- [ ] No secret, token, cookie or conversation text in database, logs or backups
- [ ] Backup default location and permissions reviewed
