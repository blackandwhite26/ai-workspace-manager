import {
  jsonValueSchema,
  settingKeySchema,
  type Provider,
  type Setting,
} from '@awm/shared-validation';
import { ServiceError, type Services } from './types';

const PROVIDERS: Provider[] = [
  ['claude', 'Claude', ['claude.ai']],
  ['chatgpt', 'ChatGPT', ['chatgpt.com', 'chat.openai.com']],
  ['deepseek', 'DeepSeek', ['chat.deepseek.com']],
  ['grok', 'Grok', ['grok.com']],
  ['gemini', 'Gemini', ['gemini.google.com']],
  ['perplexity', 'Perplexity', ['www.perplexity.ai']],
  ['custom', 'Custom provider', []],
].map(([id, name, supportedDomains]) => ({
  id: id as string,
  name: name as string,
  supportedDomains: supportedDomains as string[],
  isBuiltin: true,
}));

/**
 * Used when the UI runs in a plain browser (pnpm dev) or in tests. There is no native side:
 * settings live in memory and are lost on reload.
 */
export function createBrowserServices(): Services {
  const settings = new Map<string, Setting>();
  return {
    getAppInfo: () =>
      Promise.resolve({ appVersion: 'browser preview', schemaVersion: 0, databasePath: '' }),
    listProviders: () => Promise.resolve(PROVIDERS.map((p) => ({ ...p }))),
    getSetting: (key) => {
      if (!settingKeySchema.safeParse(key).success) {
        return Promise.reject(new ServiceError('validation', 'Invalid setting key'));
      }
      return Promise.resolve(settings.get(key) ?? null);
    },
    setSetting: (key, value) => {
      const valueJson = JSON.stringify(value);
      if (!settingKeySchema.safeParse(key).success) {
        return Promise.reject(new ServiceError('validation', 'Invalid setting key'));
      }
      if (valueJson === undefined || !jsonValueSchema.safeParse(valueJson).success) {
        return Promise.reject(new ServiceError('validation', 'Invalid setting value'));
      }
      const saved: Setting = {
        key,
        valueJson,
        trust: 'local',
        updatedAt: new Date().toISOString(),
      };
      settings.set(key, saved);
      return Promise.resolve(saved);
    },
  };
}
