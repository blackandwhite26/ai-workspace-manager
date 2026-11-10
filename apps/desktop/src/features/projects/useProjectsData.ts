import { useCallback, useEffect, useState } from 'react';
import { useServices } from '../../services/ServicesProvider';
import {
  toServiceError,
  type ProjectFilter,
  type ProjectListItem,
  type Provider,
  type ServiceError,
  type Workspace,
} from '../../services/types';

export type ProjectsState =
  | { kind: 'loading' }
  | { kind: 'error'; error: ServiceError }
  | { kind: 'ready'; workspaces: Workspace[]; providers: Provider[]; projects: ProjectListItem[] };

export function useProjectsData(filter: ProjectFilter) {
  const services = useServices();
  const [state, setState] = useState<ProjectsState>({ kind: 'loading' });
  const { workspaceId, status, search } = filter;

  const load = useCallback(async (): Promise<void> => {
    try {
      const f: ProjectFilter = {};
      if (workspaceId) f.workspaceId = workspaceId;
      if (status) f.status = status;
      if (search) f.search = search;
      const [workspaces, providers, projects] = await Promise.all([
        services.listWorkspaces(),
        services.listProviders(),
        services.listProjects(f),
      ]);
      setState({ kind: 'ready', workspaces, providers, projects });
    } catch (error) {
      setState({ kind: 'error', error: toServiceError(error) });
    }
  }, [services, workspaceId, status, search]);

  useEffect(() => {
    void load();
  }, [load]);

  return { state, reload: load };
}
