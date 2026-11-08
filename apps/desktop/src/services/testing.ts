import { createBrowserServices } from './browser';
import type { Services } from './types';

/** In-memory services with selected methods replaced. For component tests. */
export function fakeServices(overrides: Partial<Services> = {}): Services {
  return { ...createBrowserServices(), ...overrides };
}
