import { useCallback, useEffect, useState } from 'react';
import { useServices } from '../../services/ServicesProvider';
import {
  toServiceError,
  type ChromeStatus,
  type Provider,
  type ServiceError,
  type Workspace,
} from '../../services/types';

export type ProfilesState =
  | { kind: 'loading' }
  | { kind: 'error'; error: ServiceError }
  | { kind: 'ready'; status: ChromeStatus; providers: Provider[]; workspaces: Workspace[] };

/** Loads everything the Profiles page needs. `reload` keeps showing old data while refreshing. */
export function useProfilesData() {
  const services = useServices();
  const [state, setState] = useState<ProfilesState>({ kind: 'loading' });
  const [refreshing, setRefreshing] = useState(false);

  const load = useCallback(async (): Promise<void> => {
    setRefreshing(true);
    try {
      const [status, providers, workspaces] = await Promise.all([
        services.getChromeStatus(),
        services.listProviders(),
        services.listWorkspaces(),
      ]);
      setState({ kind: 'ready', status, providers, workspaces });
    } catch (error) {
      setState({ kind: 'error', error: toServiceError(error) });
    } finally {
      setRefreshing(false);
    }
  }, [services]);

  useEffect(() => {
    void load();
  }, [load]);

  return { state, refreshing, reload: load };
}
