/** Shared domain types. Keep in sync with docs/DATABASE.md and docs/PRD.md. */

export type QuotaStatus =
  'available' | 'limit_reached' | 'reset_pending' | 'unknown' | 'monitoring_unavailable';

export type Confidence = 'high' | 'medium' | 'low';
export type EvidenceType = 'provider_message' | 'provider_timestamp' | 'manual';
export type ResetKind = 'provider_explicit' | 'configured_rule' | 'manual' | 'unknown';

export interface QuotaDetectionResult {
  providerId: string;
  status: QuotaStatus;
  /** UTC instant, ISO-8601 with Z. */
  detectedAt: string;
  /** Only when the provider states the reset explicitly. */
  resetAt?: string;
  confidence: Confidence;
  evidenceType: EvidenceType;
}

export type SessionStatus = 'running' | 'completed';

export interface WorkSession {
  id: string;
  workspaceId: string;
  projectId: string;
  taskId?: string;
  startedAt: string;
  endedAt?: string;
  status: SessionStatus;
  summary?: string;
  nextAction?: string;
}

export const PROTOCOL_VERSION = 1 as const;

/** Closed set of native-messaging message types (see docs/SPIKE-0.md section 3). */
export const MESSAGE_TYPES = [
  'hello',
  'register',
  'quota_event',
  'heartbeat',
  'ack',
  'error',
] as const;
export type MessageType = (typeof MESSAGE_TYPES)[number];
