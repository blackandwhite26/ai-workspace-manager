import { describe, expect, it } from 'vitest';
import { MESSAGE_TYPES, PROTOCOL_VERSION } from '../src/index';

describe('native messaging protocol constants', () => {
  it('starts at protocol version 1', () => {
    expect(PROTOCOL_VERSION).toBe(1);
  });

  it('keeps the message-type enum closed and exact', () => {
    expect([...MESSAGE_TYPES]).toEqual([
      'hello',
      'register',
      'quota_event',
      'heartbeat',
      'ack',
      'error',
    ]);
  });
});
