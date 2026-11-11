import { useCallback, useState } from 'react';
import { Link, useParams } from 'react-router';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { Modal } from '../../components/ui/Modal';
import { Tabs } from '../../components/ui/Tabs';
import { buttonClass, inputClass, primaryButtonClass } from '../../components/ui/classes';
import { useLoad } from '../../hooks/useLoad';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError } from '../../services/types';
import { HistoryTab } from './HistoryTab';
import { NotesTab } from './NotesTab';
import { OverviewTab } from './OverviewTab';
import { statusLabel } from './labels';

const TABS = [
  { id: 'overview', label: 'Overview' },
  { id: 'notes', label: 'Notes' },
  { id: 'history', label: 'History' },
] as const;
type TabId = (typeof TABS)[number]['id'];

export function ProjectDetailPage() {
  const { projectId = '' } = useParams();
  const services = useServices();
  const load = useCallback(() => services.getProjectOverview(projectId), [services, projectId]);
  const { state } = useLoad(load);
  const [tab, setTab] = useState<TabId>('overview');
  const [notice, setNotice] = useState<{ kind: 'ok' | 'error'; text: string } | null>(null);
  const [fallbackText, setFallbackText] = useState<string | null>(null);

  async function copyHandoff() {
    setNotice(null);
    let text: string;
    try {
      text = await services.getHandoffContext(projectId);
    } catch (error) {
      setNotice({ kind: 'error', text: toServiceError(error).message });
      return;
    }
    try {
      await navigator.clipboard.writeText(text);
      setNotice({ kind: 'ok', text: 'Handoff context copied to the clipboard.' });
    } catch {
      // Clipboard access can be refused; let the person copy it by hand.
      setFallbackText(text);
    }
  }

  if (state.kind === 'loading') return <LoadingState label="Loading project" />;
  if (state.kind === 'error') {
    return (
      <ErrorState title="Could not load this project" message={state.error.message}>
        <Link to="/projects" className={buttonClass}>
          Back to projects
        </Link>
      </ErrorState>
    );
  }

  const o = state.data;
  return (
    <article aria-label={`Project ${o.project.name}`} className="space-y-4">
      <header className="flex flex-wrap items-start gap-3">
        <div className="min-w-0 flex-1">
          <p className="text-xs text-muted">
            <Link to="/projects" className="hover:text-fg">
              Projects
            </Link>
            {' / '}
            <Link to={`/workspaces/${o.workspace.id}`} className="hover:text-fg">
              {o.workspace.name}
            </Link>
          </p>
          <h2 className="mt-1 flex items-center gap-2 text-lg font-semibold">
            <span className="truncate">{o.project.name}</span>
            {o.isActive ? (
              <span className="rounded bg-accent px-1.5 py-0.5 text-xs font-medium text-accent-fg">
                Active project
              </span>
            ) : null}
            {o.project.status !== 'active' ? (
              <span className="rounded border border-line px-1.5 py-0.5 text-xs font-normal text-muted">
                {statusLabel(o.project.status)}
              </span>
            ) : null}
          </h2>
        </div>
        <button type="button" className={primaryButtonClass} onClick={() => void copyHandoff()}>
          Copy handoff context
        </button>
      </header>

      <div aria-live="polite" className="min-h-5">
        {notice ? (
          <p
            role={notice.kind === 'error' ? 'alert' : 'status'}
            className={notice.kind === 'error' ? 'text-danger' : 'text-muted'}
          >
            {notice.text}
          </p>
        ) : null}
      </div>

      <Tabs label="Project sections" tabs={TABS} active={tab} onChange={setTab}>
        {tab === 'overview' ? <OverviewTab overview={o} /> : null}
        {tab === 'notes' ? <NotesTab projectId={projectId} /> : null}
        {tab === 'history' ? <HistoryTab projectId={projectId} /> : null}
      </Tabs>

      {fallbackText !== null ? (
        <Modal title="Copy handoff context" onClose={() => setFallbackText(null)}>
          <p className="mt-2 text-muted">
            Automatic copying was not allowed here. Select the text below and copy it.
          </p>
          <textarea
            readOnly
            aria-label="Handoff context"
            rows={12}
            className={`${inputClass} mt-3 font-mono text-xs`}
            value={fallbackText}
            onFocus={(e) => e.currentTarget.select()}
          />
          <div className="mt-4 flex justify-end">
            <button type="button" className={buttonClass} onClick={() => setFallbackText(null)}>
              Close
            </button>
          </div>
        </Modal>
      ) : null}
    </article>
  );
}
