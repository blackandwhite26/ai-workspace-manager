# Chrome Extension and Native Host

Status: **provisional until Spike 0 completes** (`SPIKE-0.md`). Update this file with the spike results.

## 1. Role

The extension does detection and transport only. It holds no business logic, no project data, and never reads conversation content. The desktop app is the source of truth.

## 2. Structure

```text
apps/extension/
  manifest.json
  src/
    background/service-worker.ts
    content/
      providers/ (claude.ts, chatgpt.ts, deepseek.ts, grok.ts)
      shared/ (detector.ts, observer.ts, types.ts)
    popup/
apps/native-host/src/
```

Independently buildable with its own scripts. Provider adapters are registered by ID and domain.

## 3. Provider adapter contract

```ts
interface AIProviderAdapter {
  id: string;
  name: string;
  supportedDomains: string[];
  detectQuotaState(document: Document): Promise<QuotaDetectionResult>;
}

interface QuotaDetectionResult {
  providerId: string;
  status: "available" | "limit_reached" | "reset_pending" | "unknown" | "monitoring_unavailable";
  detectedAt: string;      // UTC instant
  resetAt?: string;        // only when the provider states it explicitly
  confidence: "high" | "medium" | "low";
  evidenceType: "provider_message" | "provider_timestamp" | "manual";
}
```

## 4. Detection rules

- One independent implementation per provider; no universal detector.
- Scope observation to the notice or banner region with targeted selectors, not the whole page and never the conversation body.
- Debounce MutationObserver callbacks; deduplicate events with a stable `dedupe_key`.
- Report `unknown` or `monitoring_unavailable` rather than guessing. Never invent a reset time.
- A provider is "supported" only after fixture tests including near-miss pages and a recorded false-positive rate.

## 5. Permissions

`nativeMessaging`, `storage`, `activeTab` only if needed, host permissions for supported AI sites. Nothing else. No cookies, tokens, passwords or content.

## 6. Messaging

Flow: content script → service worker → native host → named pipe → desktop. Protocol v1 fields and limits are in `SPIKE-0.md` §3 and are finalized in an ADR. Closed message-type enum, schema validation, 64 KB limit, rate limiting.

## 7. Offline behaviour

When the desktop is not running or the port is down, events enter a bounded queue in `chrome.storage.local` (200 entries, oldest dropped) with idempotency keys and original timestamps, and flush in order on reconnect.

## 8. Pairing

On first run the extension generates a random `install_id` and shows a six-character code. The user enters it in the desktop app, which binds the install to a workspace. Re-pairing is required after reinstall. The profile directory name is never inferred from page scripts.

## 9. Distribution and registration

- Pinned manifest `key` fixes the extension ID (set in US-0001, verified in S1).
- Host manifest and registry key are created per user under HKCU by the installer; `allowed_origins` contains only the pinned ID.
- Distribution channel (unlisted Web Store, unpacked, or policy) is decided by the spike and recorded in `DECISIONS.md`.

## 10. Versioning

Extension, host and desktop each report protocol versions in `hello`. Incompatible versions show an update prompt in the desktop app and Diagnostics page; messages are never silently dropped.

## 11. Provider status table

Updated as providers are validated.

| Provider | Status | Notes |
|---|---|---|
| Claude | Not started | Candidate for the first validated provider |
| ChatGPT | Not started | |
| DeepSeek | Not started | |
| Grok | Not started | |
| Gemini | Manual only | No adapter planned for MVP |
| Perplexity | Manual only | No adapter planned for MVP |
