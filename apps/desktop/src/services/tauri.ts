import { invoke } from '@tauri-apps/api/core';
import {
  appInfoSchema,
  jsonValueSchema,
  providerSchema,
  settingKeySchema,
  settingSchema,
} from '@awm/shared-validation';
import type { z } from 'zod';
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
  };
}
