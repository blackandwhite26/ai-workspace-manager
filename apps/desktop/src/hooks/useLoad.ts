import { useCallback, useEffect, useState } from 'react';
import { toServiceError, type ServiceError } from '../services/types';

export type LoadState<T> =
  { kind: 'loading' } | { kind: 'error'; error: ServiceError } | { kind: 'ready'; data: T };

/** Runs `load` on mount and whenever it changes. Memoize `load` with useCallback. */
export function useLoad<T>(load: () => Promise<T>) {
  const [state, setState] = useState<LoadState<T>>({ kind: 'loading' });

  const run = useCallback(async (): Promise<void> => {
    try {
      setState({ kind: 'ready', data: await load() });
    } catch (error) {
      setState({ kind: 'error', error: toServiceError(error) });
    }
  }, [load]);

  useEffect(() => {
    void run();
  }, [run]);

  return { state, reload: run };
}
