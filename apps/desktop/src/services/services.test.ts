import { beforeEach, describe, expect, it, vi } from 'vitest';

const invoke = vi.fn();
vi.mock('@tauri-apps/api/core', () => ({ invoke: (...args: unknown[]) => invoke(...args) }));

import { createBrowserServices } from './browser';
import { createTauriServices } from './tauri';
import { ServiceError } from './types';

beforeEach(() => invoke.mockReset());

describe('tauri services', () => {
  it('calls the right commands and validates responses', async () => {
    const services = createTauriServices();
    invoke.mockResolvedValueOnce([
      { id: 'claude', name: 'Claude', supportedDomains: ['claude.ai'], isBuiltin: true },
    ]);
    expect(await services.listProviders()).toHaveLength(1);
    expect(invoke).toHaveBeenLastCalledWith('list_providers', undefined);

    invoke.mockResolvedValueOnce({
      key: 'theme',
      valueJson: '"dark"',
      trust: 'local',
      updatedAt: '2026-11-07T10:00:00.000Z',
    });
    const saved = await services.setSetting('theme', 'dark');
    expect(saved.valueJson).toBe('"dark"');
    expect(invoke).toHaveBeenLastCalledWith('set_setting', { key: 'theme', valueJson: '"dark"' });

    invoke.mockResolvedValueOnce(null);
    expect(await services.getSetting('missing')).toBeNull();
  });

  it('rejects malformed native responses with invalid_response', async () => {
    invoke.mockResolvedValueOnce([{ id: 'claude' }]);
    await expect(createTauriServices().listProviders()).rejects.toMatchObject({
      code: 'invalid_response',
    });
  });

  it('turns native command errors into ServiceError with the stable code', async () => {
    invoke.mockRejectedValueOnce({ code: 'database', message: 'locked' });
    await expect(createTauriServices().getAppInfo()).rejects.toMatchObject({
      code: 'database',
      message: 'locked',
    });
  });

  it('validates input before crossing into Rust', async () => {
    const services = createTauriServices();
    await expect(services.setSetting('Bad Key', 1)).rejects.toMatchObject({ code: 'validation' });
    await expect(services.getSetting('')).rejects.toBeInstanceOf(ServiceError);
    await expect(services.setSetting('ok', undefined)).rejects.toMatchObject({
      code: 'validation',
    });
    expect(invoke).not.toHaveBeenCalled();
  });
});

describe('browser services', () => {
  it('lists the seven builtin providers', async () => {
    const providers = await createBrowserServices().listProviders();
    expect(providers.map((p) => p.id)).toEqual([
      'claude',
      'chatgpt',
      'deepseek',
      'grok',
      'gemini',
      'perplexity',
      'custom',
    ]);
  });

  it('keeps settings in memory and validates like the real thing', async () => {
    const services = createBrowserServices();
    expect(await services.getSetting('theme')).toBeNull();
    await services.setSetting('theme', 'light');
    expect((await services.getSetting('theme'))?.valueJson).toBe('"light"');
    await expect(services.setSetting('Bad Key', 1)).rejects.toMatchObject({ code: 'validation' });
  });
});
