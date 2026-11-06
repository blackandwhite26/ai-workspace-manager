# Spike 0 — Native Messaging and Extension Risks

**Timebox:** 5 working days, solo. **Position:** Sprint 1.5, after the database sprint and before Chrome work. **Story:** US-0151.
**Output:** throwaway prototype code plus ADRs recorded in `DECISIONS.md`. Prototype code is not merged as production code.

## 1. Questions

| # | Question | Risk if wrong |
|---|---|---|
| S1 | How is the extension distributed and its ID kept stable? | Host allow-list breaks on every machine |
| S2 | Can the installer register the host per user (HKCU) without elevation, and does uninstall clean up? | Broken installs, registry residue |
| S3 | What IPC connects up to six host processes to the one desktop app? | Security hole or fragile design |
| S4 | Does the MV3 service worker keep a native port alive and reconnect reliably? | Silent event loss |
| S5 | What happens when the desktop app is not running? | Most common real case unhandled |
| S6 | Does pairing map installs to workspaces without ambiguity? | Quota event assigned to wrong workspace |
| S7 | Can one provider's limit state be detected on real pages, and at what accuracy? | Sprint 7C built on sand |
| S8 | Do SmartScreen and antivirus flag the unsigned host or installer? | Users cannot install |

## 2. Experiments

### S1 Extension ID and distribution (Day 1)
- Generate a keypair, put the public key in the manifest `key` field, record the ID, confirm it is identical when loaded unpacked from two folders.
- Compare: load unpacked (developer-mode banner), Chrome Web Store unlisted listing (review and policy), enterprise policy force-install (managed machines only).
- **Pass:** stable ID and a documented install path a non-developer can follow. Hypothesis to test: unlisted Web Store listing for daily use, unpacked for development.

### S2 Host registration (Days 1 to 2)
- Host manifest JSON beside the host exe with `allowed_origins` set to the pinned ID only.
- Register at `HKCU\Software\Google\Chrome\NativeMessagingHosts\<name>` via the installer technology Tauri bundling can drive.
- Test: fresh install, upgrade with a changed install path, uninstall, install while Chrome is running, standard (non-admin) account.
- **Pass:** no-elevation install works on a clean Windows 11 VM and leaves no residue after uninstall.

### S3 Host to desktop IPC (Days 2 to 3)
- Prototype a named pipe owned by the desktop app, ACL limited to the current user SID. Localhost TCP is the rejected baseline.
- Handshake: per-install secret read from a user-only file, then protocol version. Desktop validates every message and treats the host as untrusted.
- Test six simultaneous hosts, host started while the desktop is closed, desktop restarted mid-run, a second local process connecting without the secret.
- **Pass:** six hosts multiplex cleanly, unauthenticated clients are rejected, desktop remains sole database writer.

### S4 MV3 lifecycle and reconnection (Day 3)
- Open `connectNative` from the service worker. Observe idle termination, behaviour over 30 minutes, laptop sleep, Chrome restart.
- Implement reconnect with backoff and a keep-alive approach that is legitimate under current MV3 rules. Record the Chrome version tested.
- **Pass:** port re-established within 30 s of any interruption; no event loss in a scripted soak test.

### S5 Offline queue (Days 3 to 4)
- Service worker appends events to a bounded queue in `chrome.storage.local` (cap 200, oldest dropped) with idempotency key and detection timestamp. Flush in order on reconnect; desktop dedupes by `dedupe_key`, keeps original `detected_at`.
- **Pass:** events detected while the desktop was closed arrive exactly once with correct timestamps.

### S6 Pairing (Day 4)
- Extension generates `install_id` on first run and shows a six-character code. The desktop hashes and compares it (10-minute expiry, 5 attempts then lockout) and binds the install to the chosen workspace.
- Test two profiles with identical display names, and a reinstalled extension with a new `install_id`.
- **Pass:** no scenario maps an install to the wrong workspace; re-pairing under 30 seconds.

### S7 Detection feasibility (Days 4 to 5)
- Pick one provider. Collect at least 20 real samples over the week: limit-reached pages, normal pages, near-miss pages (conversation text that mentions limits).
- Build a detector scoped to the notice region, not the conversation body. Record confidence, and whether the reset is explicit, relative or absent.
- **Pass:** zero false positives on near-miss samples and at least 90% recall on true limit pages; otherwise the provider is manual-only.

### S8 Distribution friction (Day 5)
- Build the unsigned installer and host, run on a clean VM with default Defender and SmartScreen, scan with a public multi-engine service.
- **Decide:** document warnings, or budget a code-signing certificate.

## 3. Protocol v1 sketch

| Field | Rules |
|---|---|
| `v` | Integer protocol version. Desktop replies with its supported range. Mismatch triggers an update prompt, never silent drops |
| `type` | Closed enum: `hello`, `register`, `quota_event`, `heartbeat`, `ack`, `error`. Anything else rejected |
| `id` | Message UUID for idempotency and acks |
| `installId` | Extension install identifier |
| `sentAt` | UTC instant |
| `payload` | Schema-validated per type. A quota payload carries provider ID, status, optional reset instant, confidence, evidence type, nothing else |

No field may carry file paths, commands, URLs to open or page text. Maximum 64 KB per message; rate limited per install.

## 4. Day plan

| Day | Focus |
|---|---|
| 1 | S1, start S2 |
| 2 | Finish S2, start S3 |
| 3 | Finish S3, S4 soak starts |
| 4 | S5, S6, start S7 sampling |
| 5 | S7 verdict, S8, write ADRs |

## 5. Exit gate

| Outcome | Decision |
|---|---|
| S1 to S6 pass and S7 passes for one provider | Proceed. Sprint 7B and 7C cover the validated provider and hardening |
| S1 to S6 pass but S7 fails | Quota ships manual-first. Extension reduced to registration and heartbeat, or deferred |
| S2 or S3 fails with no workaround | Drop Native Messaging; manual quota only; revisit alternatives in Phase 2 |
| S8 shows blocking problems | Add code signing to the release budget before Sprint 9 |

## 6. ADRs to produce

Extension distribution · per-user registration · IPC mechanism · offline queue policy · pairing flow · protocol versioning · per-provider accept or reject.

## 7. Results log

Fill in during the spike.

| # | Result | Evidence | Decision |
|---|---|---|---|
| S1 | | | |
| S2 | | | |
| S3 | | | |
| S4 | | | |
| S5 | | | |
| S6 | | | |
| S7 | | | |
| S8 | | | |
