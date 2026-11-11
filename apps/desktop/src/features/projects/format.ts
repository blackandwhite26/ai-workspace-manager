import type { ActivityEvent } from '../../services/types';
import { statusLabel } from './labels';
import type { ProjectStatus } from '@awm/shared-validation';

/** "1h 30m", "45m", "under a minute". Durations always come from stored instants. */
export function formatDuration(seconds: number): string {
  if (seconds < 60) return 'under a minute';
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
  return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
}

/** Local date and time for an ISO instant. Falls back to the raw text if it cannot be parsed. */
export function formatDateTime(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) return iso;
  return date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' });
}

export function formatDate(isoOrDate: string): string {
  const date = new Date(isoOrDate.length === 10 ? `${isoOrDate}T00:00:00` : isoOrDate);
  if (Number.isNaN(date.getTime())) return isoOrDate;
  return date.toLocaleDateString(undefined, { dateStyle: 'medium' });
}

const SIMPLE: Record<string, string> = {
  project_created: 'Project created',
  project_updated: 'Project details updated',
  project_restored: 'Project restored from the archive',
  project_deleted: 'Project deleted',
  project_deactivated: 'No longer the active project',
};

function change(payload: string | null): { from?: string; to?: string; automatic?: boolean } {
  try {
    const parsed: unknown = payload ? JSON.parse(payload) : {};
    return typeof parsed === 'object' && parsed !== null ? (parsed as Record<string, never>) : {};
  } catch {
    return {};
  }
}

const asStatus = (s: string | undefined): string =>
  s ? statusLabel(s as ProjectStatus).toLowerCase() : 'unknown';

/** Human text for an activity event. Unknown event types are shown as-is rather than hidden. */
export function describeEvent(event: ActivityEvent): string {
  const simple = SIMPLE[event.eventType];
  if (simple) return simple;
  const c = change(event.payloadJson);
  switch (event.eventType) {
    case 'project_archived':
      return 'Project archived';
    case 'project_status_changed':
      return `Status changed from ${asStatus(c.from)} to ${asStatus(c.to)}`;
    case 'project_activated':
      return c.automatic
        ? 'Became the active project (first project of the workspace)'
        : 'Became the active project';
    default:
      return event.eventType.replace(/_/g, ' ');
  }
}
