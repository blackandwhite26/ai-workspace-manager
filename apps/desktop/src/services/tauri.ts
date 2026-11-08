import { invoke } from '@tauri-apps/api/core';
import {
  appInfoSchema,
  chromePathsSchema,
  chromeProfileDirectorySchema,
  chromeStatusSchema,
  jsonValueSchema,
  providerSchema,
  registerWorkspaceInputSchema,
  settingKeySchema,
  settingSchema,
  updateWorkspaceInputSchema,
  workspaceSchema,
} from '@awm/shared-validation';
import { z } from 'zod';
import { ServiceError, toServiceError, type Services } from './types';

/** Calls a command and validates the response, so malformed data never reaches the UI. */
async function call<S extends z.ZodType>(
  command: string,
  schema: S,
  args?: Record<string, unknown>,
): Promise<z.infer<S>> {
  let raw: unknown;
  try {
    raw = await invoke<unknown>(command, args);
  } catch (error) {
    throw toServiceError(error);
  }
  const parsed = schema.safeParse(raw);
  if (!parsed.success) {
    throw new ServiceError('invalid_response', `Unexpected response from ${command}`);
  }
  return parsed.data;
}

function validate(ok: boolean, message: string): void {
  if (!ok) throw new ServiceError('validation', message);
}

/** Parses input with the shared schema, turning failures into a `validation` ServiceError. */
function parseInput<S extends z.ZodType>(schema: S, value: unknown, what: string): z.output<S> {
  const parsed = schema.safeParse(value);
  if (!parsed.success) {
    throw new ServiceError('validation', parsed.error.issues[0]?.message ?? `Invalid ${what}`);
  }
  return parsed.data;
}

export function createTauriServices(): Services {
  return {
    getAppInfo: () => call('app_info', appInfoSchema),
    listProviders: () => call('list_providers', providerSchema.array()),
    getSetting: async (key) => {
      validate(settingKeySchema.safeParse(key).success, 'Invalid setting key');
      return (await call('get_setting', settingSchema.nullable(), { key })) ?? null;
    },
    setSetting: async (key, value) => {
      const valueJson = JSON.stringify(value);
      validate(settingKeySchema.safeParse(key).success, 'Invalid setting key');
      validate(
        valueJson !== undefined && jsonValueSchema.safeParse(valueJson).success,
        'Invalid setting value',
      );
      return call('set_setting', settingSchema, { key, valueJson });
    },

    getChromeStatus: () => call('get_chrome_status', chromeStatusSchema),
    getChromePaths: () => call('get_chrome_paths', chromePathsSchema),
    setChromePaths: async (paths) => {
      await call('set_chrome_paths', z.null(), { paths });
    },
    launchChromeProfile: async (profileDirectory) => {
      validate(
        chromeProfileDirectorySchema.safeParse(profileDirectory).success,
        'Invalid Chrome profile',
      );
      await call('launch_chrome_profile', z.null(), { profileDirectory });
    },

    listWorkspaces: () => call('list_workspaces', workspaceSchema.array()),
    registerWorkspace: async (input) => {
      const checked = parseInput(registerWorkspaceInputSchema, input, 'workspace');
      return call('register_workspace', workspaceSchema, {
        input: { ...input, name: checked.name },
      });
    },
    updateWorkspace: async (id, input) => {
      const checked = parseInput(updateWorkspaceInputSchema, input, 'workspace');
      return call('update_workspace', workspaceSchema, {
        id,
        input: { ...input, name: checked.name },
      });
    },
  };
}
