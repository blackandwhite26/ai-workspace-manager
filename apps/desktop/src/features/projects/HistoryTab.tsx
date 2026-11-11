import { useCallback } from 'react';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { useLoad } from '../../hooks/useLoad';
import { useServices } from '../../services/ServicesProvider';
import { describeEvent, formatDateTime } from './format';

export function HistoryTab({ projectId }: { projectId: string }) {
  const services = useServices();
  const load = useCallback(() => services.getProjectHistory(projectId, 100), [services, projectId]);
  const { state } = useLoad(load);

  if (state.kind === 'loading') return <LoadingState label="Loading history" />;
  if (state.kind === 'error')
    return <ErrorState title="Could not load history" message={state.error.message} />;
  if (state.data.length === 0) return <p className="text-muted">No history yet.</p>;
  return (
    <ol aria-label="Project history" className="space-y-2">
      {state.data.map((e) => (
        <li key={e.id} className="flex gap-3 rounded-md border border-line bg-surface px-3 py-2">
          <time dateTime={e.occurredAt} className="w-40 shrink-0 text-xs text-muted">
            {formatDateTime(e.occurredAt)}
          </time>
          <span>{describeEvent(e)}</span>
        </li>
      ))}
    </ol>
  );
}
