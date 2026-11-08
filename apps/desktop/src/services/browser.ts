import type { Services } from './types';

/** Used when the UI runs in a plain browser (pnpm dev) or in tests. There is no native side. */
export function createBrowserServices(): Services {
  return {
    getAppInfo: () =>
      Promise.resolve({ appVersion: 'browser preview', schemaVersion: 0, databasePath: '' }),
  };
}
