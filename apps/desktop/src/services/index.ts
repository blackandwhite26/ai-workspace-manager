import { createBrowserServices } from './browser';
import { createTauriServices } from './tauri';
import type { Services } from './types';

export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export function createServices(): Services {
  return isTauri() ? createTauriServices() : createBrowserServices();
}

export * from './types';
