import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
  chromeProfileDirectorySchema,
  createProjectInputSchema,
  dateOnlySchema,
  noteBodySchema,
  noteInputSchema,
  projectOverviewSchema,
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
  dateOnly: { valid: string[]; invalid: string[] };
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

describe('date contract and project inputs', () => {
  it('matches the Rust date rule on every shared case', () => {
    for (const v of cases.dateOnly.valid)
      expect(dateOnlySchema.safeParse(v).success, JSON.stringify(v)).toBe(true);
    for (const v of cases.dateOnly.invalid)
      expect(dateOnlySchema.safeParse(v).success, JSON.stringify(v)).toBe(false);
  });

  it('accepts empty optional dates and rejects bad enums', () => {
    const base = { workspaceId: 'w', name: ' Alpha ' };
    const ok = createProjectInputSchema.safeParse({
      ...base,
      startedOn: '',
      targetOn: null,
      priority: 'high',
      currentPhase: 'bug_fixing',
    });
    expect(ok.success).toBe(true);
    expect(ok.data?.name).toBe('Alpha');
    expect(createProjectInputSchema.safeParse({ ...base, priority: 'asap' }).success).toBe(false);
    expect(createProjectInputSchema.safeParse({ ...base, currentPhase: 'coding' }).success).toBe(
      false,
    );
    expect(createProjectInputSchema.safeParse({ ...base, startedOn: '2026-02-30' }).success).toBe(
      false,
    );
    expect(
      createProjectInputSchema.safeParse({ ...base, description: 'x'.repeat(2001) }).success,
    ).toBe(false);
  });

  it('validates notes like the core does', () => {
    expect(noteBodySchema.safeParse('# Title\n\n- item\ttabbed').success).toBe(true);
    for (const bad of ['', '  \n ', 'bell\u0007', 'x'.repeat(20_001)])
      expect(noteBodySchema.safeParse(bad).success, JSON.stringify(bad)).toBe(false);
    expect(noteInputSchema.safeParse({ kind: 'memo', bodyMd: 'x' }).success).toBe(false);
  });

  it('accepts a project overview as the Rust side serializes it, with nulls', () => {
    const project = {
      id: 'p',
      workspaceId: 'w',
      name: 'A',
      description: null,
      status: 'active',
      priority: 'medium',
      currentPhase: 'planning',
      startedOn: null,
      targetOn: null,
      createdAt: 'x',
      updatedAt: 'x',
    };
    const overview = {
      project,
      workspace: { id: 'w', name: 'W', providerId: 'claude' },
      isActive: true,
      sprint: null,
      tasks: { todo: 0, inProgress: 0, blocked: 0, done: 0, total: 0, open: 0 },
      nextAction: null,
      lastSession: null,
      repositoryPath: null,
    };
    expect(projectOverviewSchema.safeParse(overview).success).toBe(true);
    expect(
      projectOverviewSchema.safeParse({ ...overview, project: { ...project, status: 'done' } })
        .success,
    ).toBe(false);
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
