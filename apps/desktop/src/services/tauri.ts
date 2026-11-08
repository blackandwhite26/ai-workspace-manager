import { invoke } from '@tauri-apps/api/core';
import { toServiceError, type AppInfo, type Services } from './types';

async function call<T>(command: string): Promise<T> {
  try {
    return await invoke<T>(command);
  } catch (error) {
    throw toServiceError(error);
  }
}

export function createTauriServices(): Services {
  return { getAppInfo: () => call<AppInfo>('app_info') };
}
