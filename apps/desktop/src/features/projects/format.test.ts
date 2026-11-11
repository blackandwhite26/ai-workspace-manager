import { describe, expect, it } from 'vitest';
import type { ActivityEvent } from '../../services/types';
import { describeEvent, formatDuration } from './format';

const event = (eventType: string, payloadJson: string | null = null): ActivityEvent => ({
  id: 'e',
  workspaceId: 'w',
  projectId: 'p',
  entityType: 'project',
  entityId: 'p',
  eventType,
  payloadJson,
  occurredAt: '2026-11-06T08:00:00.000Z',
});

describe('formatDuration', () => {
  it('formats seconds, minutes and hours', () => {
    expect([0, 59, 60, 600, 3599, 3600, 5400, 36_000].map(formatDuration)).toEqual([
      'under a minute',
      'under a minute',
      '1m',
      '10m',
      '59m',
      '1h 0m',
      '1h 30m',
      '10h 0m',
    ]);
  });
});

describe('describeEvent', () => {
  it('describes the events the core records', () => {
    expect(describeEvent(event('project_created'))).toBe('Project created');
    expect(describeEvent(event('project_archived', '{"from":"active","to":"archived"}'))).toBe(
      'Project archived',
    );
    expect(describeEvent(event('project_status_changed', '{"from":"active","to":"paused"}'))).toBe(
      'Status changed from active to paused',
    );
    expect(describeEvent(event('project_activated', '{"automatic":true}'))).toContain(
      'first project',
    );
    expect(describeEvent(event('project_activated'))).toBe('Became the active project');
  });

  it('survives broken payloads and unknown types', () => {
    expect(describeEvent(event('project_status_changed', '{broken'))).toBe(
      'Status changed from unknown to unknown',
    );
    expect(describeEvent(event('something_new'))).toBe('something new');
  });
});
