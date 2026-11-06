import { PROTOCOL_VERSION } from '@awm/shared-types';

// Foundation stub (US-0001). Native Messaging, pairing and the offline queue are
// built after Spike 0 (US-0151) and in Sprint 7B. No business logic belongs here.
chrome.runtime.onInstalled.addListener(() => {
  console.info(`AI Workspace Manager extension installed (protocol v${PROTOCOL_VERSION})`);
});
