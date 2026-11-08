import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  chromeProfileDirectorySchema,
  chromeStatusSchema,
  entityNameSchema,
  jsonValueSchema,
  providerSchema,
  settingKeySchema,
  settingSchema,
} from '../src/index';

interface Cases {
  settingKey: { valid: string[]; invalid: string[] };
  entityName: { valid: { input: string; normalized: string }[]; invalid: string[] };
  jsonValue: { valid: string[]; invalid: string[] };
  chromeProfileDirectory: { valid: string[]; invalid: string[] };
}

const cases = JSON.parse(
  readFileSync(new URL('../fixtures/validation-cases.json', import.meta.url), 'utf8'),
) as Cases;

describe('shared contract (same cases as the Rust tests)', () => {
  it.each(cases.settingKey.valid)('accepts setting key %s', (k) => {
    expect(settingKeySchema.safeParse(k).success).toBe(true);
  });
  it.each(cases.settingKey.invalid)('rejects setting key %s', (k) => {
    expect(settingKeySchema.safeParse(k).success).toBe(false);
  });

  it('accepts and normalizes entity names', () => {
    for (const { input, normalized } of cases.entityName.valid) {
      const r = entityNameSchema.safeParse(input);
      expect(r.success, JSON.stringify(input)).toBe(true);
      expect(r.data).toBe(normalized);
    }
  });
  it('rejects invalid entity names', () => {
    for (const input of cases.entityName.invalid) {
      expect(entityNameSchema.safeParse(input).success, JSON.stringify(input)).toBe(false);
    }
  });

  it('validates JSON values', () => {
    for (const v of cases.jsonValue.valid)
      expect(jsonValueSchema.safeParse(v).success, v).toBe(true);
    for (const v of cases.jsonValue.invalid)
      expect(jsonValueSchema.safeParse(v).success, v).toBe(false);
    expect(jsonValueSchema.safeParse(`"${'x'.repeat(64 * 1024)}"`).success).toBe(false);
  });
});

describe('chrome profile directory contract', () => {
  it('matches the Rust rule on every shared case', () => {
    for (const v of cases.chromeProfileDirectory.valid) {
      expect(chromeProfileDirectorySchema.safeParse(v).success, JSON.stringify(v)).toBe(true);
    }
    for (const v of cases.chromeProfileDirectory.invalid) {
      expect(chromeProfileDirectorySchema.safeParse(v).success, JSON.stringify(v)).toBe(false);
    }
  });
});

describe('native response shapes', () => {
  it('accepts a Chrome status as the Rust side serializes it', () => {
    const status = {
      executable: { path: 'C:/Chrome/chrome.exe', source: 'local_app_data' },
      executableProblem: null,
      userDataDir: { path: 'C:/UD', localState: 'C:/UD/Local State', isCustom: false },
      userDataProblem: null,
      profiles: [
        {
          directory: 'Default',
          displayName: 'Personal',
          userName: null,
          avatarIndex: 26,
          isLastUsed: true,
          existsOnDisk: true,
          duplicateDisplayName: false,
          workspace: null,
        },
      ],
      missingProfiles: [],
      warnings: [],
    };
    expect(chromeStatusSchema.safeParse(status).success).toBe(true);
    expect(
      chromeStatusSchema.safeParse({ ...status, executable: { path: 'x', source: 'registry' } })
        .success,
    ).toBe(false);
  });

  it('accepts what the Rust side serializes', () => {
    expect(
      providerSchema.safeParse({
        id: 'claude',
        name: 'Claude',
        supportedDomains: ['claude.ai'],
        isBuiltin: true,
      }).success,
    ).toBe(true);
    expect(
      settingSchema.safeParse({
        key: 'theme',
        valueJson: '"dark"',
        trust: 'local',
        updatedAt: '2026-11-07T10:00:00.000Z',
      }).success,
    ).toBe(true);
  });

  it('rejects malformed responses instead of passing them to the UI', () => {
    expect(providerSchema.safeParse({ id: 'claude' }).success).toBe(false);
    expect(
      settingSchema.safeParse({ key: 'k', valueJson: '1', trust: 'trusted', updatedAt: 'x' })
        .success,
    ).toBe(false);
  });
});
