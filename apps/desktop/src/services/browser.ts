import {
  chromeProfileDirectorySchema,
  entityNameSchema,
  jsonValueSchema,
  settingKeySchema,
  type ChromePaths,
  type ChromeStatus,
  type Provider,
  type Setting,
  type Workspace,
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

/** Sample Chrome profiles shown in the browser preview (two share a display name on purpose). */
const SAMPLE_PROFILES = [
  {
    directory: 'Default',
    displayName: 'Personal',
    userName: 'me@example.com',
    avatarIndex: 26,
    isLastUsed: true,
  },
  {
    directory: 'Profile 1',
    displayName: 'Work',
    userName: null,
    avatarIndex: 3,
    isLastUsed: false,
  },
  {
    directory: 'Profile 2',
    displayName: 'Work',
    userName: null,
    avatarIndex: 5,
    isLastUsed: false,
  },
] as const;

function reject(code: string, message: string): Promise<never> {
  return Promise.reject(new ServiceError(code, message));
}

/**
 * Used when the UI runs in a plain browser (pnpm dev) or in tests. There is no native side:
 * everything lives in memory and is lost on reload. It enforces the same rules as the real core.
 */
export function createBrowserServices(): Services {
  const settings = new Map<string, Setting>();
  const workspaces: Workspace[] = [];
  let paths: ChromePaths = { executable: null, userDataDir: null };
  let counter = 0;

  const validProvider = (id: string) => PROVIDERS.some((p) => p.id === id);
  const label = (v: string | null | undefined) => (v && v.trim() ? v.trim() : null);

  return {
    getAppInfo: () =>
      Promise.resolve({ appVersion: 'browser preview', schemaVersion: 0, databasePath: '' }),
    listProviders: () => Promise.resolve(PROVIDERS.map((p) => ({ ...p }))),

    getSetting: (key) => {
      if (!settingKeySchema.safeParse(key).success)
        return reject('validation', 'Invalid setting key');
      return Promise.resolve(settings.get(key) ?? null);
    },
    setSetting: (key, value) => {
      const valueJson = JSON.stringify(value);
      if (!settingKeySchema.safeParse(key).success)
        return reject('validation', 'Invalid setting key');
      if (valueJson === undefined || !jsonValueSchema.safeParse(valueJson).success) {
        return reject('validation', 'Invalid setting value');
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

    getChromeStatus: () => {
      const status: ChromeStatus = {
        executable: {
          path: 'C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe',
          source: 'program_files',
        },
        executableProblem: null,
        userDataDir: {
          path: 'C:\\Users\\you\\AppData\\Local\\Google\\Chrome\\User Data',
          localState: '',
          isCustom: false,
        },
        userDataProblem: null,
        profiles: SAMPLE_PROFILES.map((p) => {
          const w = workspaces.find((x) => x.chromeProfileDirectory === p.directory);
          return {
            ...p,
            existsOnDisk: true,
            duplicateDisplayName:
              SAMPLE_PROFILES.filter((o) => o.displayName === p.displayName).length > 1,
            workspace: w ? { id: w.id, name: w.name, providerId: w.providerId } : null,
          };
        }),
        missingProfiles: [],
        warnings: [],
      };
      return Promise.resolve(status);
    },
    getChromePaths: () => Promise.resolve({ ...paths }),
    setChromePaths: (next) => {
      paths = { executable: label(next.executable), userDataDir: label(next.userDataDir) };
      return Promise.resolve();
    },
    launchChromeProfile: (dir) => {
      if (!chromeProfileDirectorySchema.safeParse(dir).success) {
        return reject('chrome_invalid_profile_name', 'invalid Chrome profile name');
      }
      return Promise.resolve();
    },

    listWorkspaces: () => Promise.resolve(workspaces.map((w) => ({ ...w }))),
    registerWorkspace: (input) => {
      const name = entityNameSchema.safeParse(input.name);
      if (!name.success) return reject('validation', 'Invalid name');
      if (!chromeProfileDirectorySchema.safeParse(input.chromeProfileDirectory).success) {
        return reject('validation', 'Invalid Chrome profile');
      }
      if (!validProvider(input.providerId)) return reject('validation', 'Unknown provider');
      const existing = workspaces.find(
        (w) => w.chromeProfileDirectory === input.chromeProfileDirectory,
      );
      if (existing) {
        return reject(
          'conflict',
          `Chrome profile '${input.chromeProfileDirectory}' is already assigned to '${existing.name}'`,
        );
      }
      const now = new Date().toISOString();
      const workspace: Workspace = {
        id: `preview-${++counter}`,
        name: name.data,
        providerId: input.providerId,
        providerAccountLabel: label(input.accountLabel),
        planTier: null,
        chromeProfileDirectory: input.chromeProfileDirectory,
        chromeProfileName: label(input.chromeProfileName),
        isEnabled: true,
        monitoringEnabled: true,
        createdAt: now,
        updatedAt: now,
      };
      workspaces.push(workspace);
      return Promise.resolve({ ...workspace });
    },
    updateWorkspace: (id, input) => {
      const name = entityNameSchema.safeParse(input.name);
      if (!name.success) return reject('validation', 'Invalid name');
      if (!validProvider(input.providerId)) return reject('validation', 'Unknown provider');
      const w = workspaces.find((x) => x.id === id);
      if (!w) return reject('not_found', `workspace ${id}`);
      Object.assign(w, {
        name: name.data,
        providerId: input.providerId,
        providerAccountLabel: label(input.accountLabel),
        updatedAt: new Date().toISOString(),
      });
      return Promise.resolve({ ...w });
    },
  };
}
