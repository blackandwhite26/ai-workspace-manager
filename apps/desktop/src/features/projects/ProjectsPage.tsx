import { PROJECT_STATUSES, type ProjectStatus } from '@awm/shared-validation';
import { Plus } from 'lucide-react';
import { useId, useMemo, useState } from 'react';
import { Link } from 'react-router';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { ConfirmDialog } from '../../components/ui/ConfirmDialog';
import {
  buttonClass,
  controlClass,
  inputClass,
  primaryButtonClass,
} from '../../components/ui/classes';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError, type Project, type ProjectListItem } from '../../services/types';
import { ProjectDialog } from './ProjectDialog';
import { phaseLabel, priorityLabel, statusLabel } from './labels';
import { useDebounced } from './useDebounced';
import { useProjectsData } from './useProjectsData';

type Notice = { kind: 'ok' | 'error'; text: string } | null;
type DialogState =
  { mode: 'create'; workspaceId: string | undefined } | { mode: 'edit'; project: Project } | null;

/** "open" hides archived projects, which is the default view. */
type StatusFilter = 'open' | ProjectStatus;

export function ProjectsPage() {
  const services = useServices();
  const [query, setQuery] = useState('');
  const [workspaceFilter, setWorkspaceFilter] = useState('all');
  const [statusFilter, setStatusFilter] = useState<StatusFilter>('open');
  const [dialog, setDialog] = useState<DialogState>(null);
  const [confirmDelete, setConfirmDelete] = useState<ProjectListItem | null>(null);
  const [notice, setNotice] = useState<Notice>(null);
  const searchId = useId();
  const workspaceId = useId();
  const statusId = useId();
  const search = useDebounced(query.trim(), 150);

  const { state, reload } = useProjectsData({
    ...(workspaceFilter !== 'all' ? { workspaceId: workspaceFilter } : {}),
    ...(statusFilter !== 'open' ? { status: statusFilter } : {}),
    ...(search ? { search } : {}),
  });

  const providerName = useMemo(
    () => new Map((state.kind === 'ready' ? state.providers : []).map((p) => [p.id, p.name])),
    [state],
  );

  if (state.kind === 'loading') return <LoadingState label="Loading projects" />;
  if (state.kind === 'error') {
    return (
      <ErrorState title="Could not load projects" message={state.error.message}>
        <button type="button" className={buttonClass} onClick={() => void reload()}>
          Try again
        </button>
      </ErrorState>
    );
  }

  const { workspaces, projects } = state;

  async function run(action: () => Promise<unknown>, success: string) {
    setNotice(null);
    try {
      await action();
      setNotice({ kind: 'ok', text: success });
      await reload();
    } catch (error) {
      setNotice({ kind: 'error', text: toServiceError(error).message });
    }
  }

  if (workspaces.length === 0) {
    return (
      <div className="max-w-xl rounded-lg border border-dashed border-line p-8 text-center">
        <h2 className="font-semibold">No workspaces yet</h2>
        <p className="mt-1 text-muted">
          Projects belong to a workspace. Register a Chrome profile first.
        </p>
        <Link to="/profiles" className={`${primaryButtonClass} mt-4`}>
          Go to Profiles
        </Link>
      </div>
    );
  }

  const shownWorkspaces = workspaces.filter(
    (w) => workspaceFilter === 'all' || w.id === workspaceFilter,
  );

  return (
    <section aria-label="Projects" className="space-y-4">
      <div className="flex flex-wrap items-end gap-3">
        <div>
          <label htmlFor={searchId} className="mb-1 block text-xs text-muted">
            Search projects
          </label>
          <input
            id={searchId}
            className={`${inputClass} w-64`}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Name or description"
          />
        </div>
        <div>
          <label htmlFor={workspaceId} className="mb-1 block text-xs text-muted">
            Workspace
          </label>
          <select
            id={workspaceId}
            className={inputClass}
            value={workspaceFilter}
            onChange={(e) => setWorkspaceFilter(e.target.value)}
          >
            <option value="all">All workspaces</option>
            {workspaces.map((w) => (
              <option key={w.id} value={w.id}>
                {w.name}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label htmlFor={statusId} className="mb-1 block text-xs text-muted">
            Status
          </label>
          <select
            id={statusId}
            className={inputClass}
            value={statusFilter}
            onChange={(e) => setStatusFilter(e.target.value as StatusFilter)}
          >
            <option value="open">Not archived</option>
            {PROJECT_STATUSES.map((s) => (
              <option key={s} value={s}>
                {statusLabel(s)}
              </option>
            ))}
          </select>
        </div>
        <button
          type="button"
          className={`${primaryButtonClass} ml-auto`}
          onClick={() => setDialog({ mode: 'create', workspaceId: shownWorkspaces[0]?.id })}
        >
          <Plus aria-hidden="true" className="size-4" />
          New project
        </button>
      </div>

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

      {shownWorkspaces.map((w) => {
        const mine = projects.filter((p) => p.workspaceId === w.id);
        return (
          <section
            key={w.id}
            aria-label={`Projects in ${w.name}`}
            className="rounded-lg border border-line"
          >
            <header className="flex items-center gap-3 border-b border-line bg-surface px-4 py-2">
              <h2 className="font-semibold">{w.name}</h2>
              <span className="text-xs text-muted">
                {providerName.get(w.providerId) ?? w.providerId}
              </span>
              <button
                type="button"
                className={`${buttonClass} ml-auto`}
                onClick={() => setDialog({ mode: 'create', workspaceId: w.id })}
                aria-label={`New project in ${w.name}`}
              >
                <Plus aria-hidden="true" className="size-4" />
                New project
              </button>
            </header>
            {mine.length === 0 ? (
              <p className="px-4 py-6 text-center text-muted">
                {search || statusFilter !== 'open'
                  ? 'No projects match your filters.'
                  : 'No projects yet. Create the first one.'}
              </p>
            ) : (
              <ul>
                {mine.map((p) => (
                  <li
                    key={p.id}
                    aria-label={p.name}
                    className="flex flex-wrap items-center gap-3 border-b border-line px-4 py-3 last:border-0"
                  >
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2">
                        <Link
                          to={`/projects/${p.id}`}
                          className="truncate font-medium hover:underline"
                        >
                          {p.name}
                        </Link>
                        {p.isActive ? (
                          <span className="rounded bg-accent px-1.5 py-0.5 text-xs font-medium text-accent-fg">
                            Active project
                          </span>
                        ) : null}
                        {p.status !== 'active' ? (
                          <span className="rounded border border-line px-1.5 py-0.5 text-xs text-muted">
                            {statusLabel(p.status)}
                          </span>
                        ) : null}
                      </div>
                      <p className="mt-0.5 text-xs text-muted">
                        {priorityLabel(p.priority)} priority
                        {p.currentPhase ? ` · ${phaseLabel(p.currentPhase)}` : ''}
                        {` · ${p.openTasks} open ${p.openTasks === 1 ? 'task' : 'tasks'}`}
                        {p.targetOn ? ` · due ${p.targetOn}` : ''}
                      </p>
                    </div>
                    <div className="flex flex-wrap items-center gap-2">
                      {p.status === 'archived' ? (
                        <button
                          type="button"
                          className={buttonClass}
                          onClick={() =>
                            void run(() => services.restoreProject(p.id), `Restored ${p.name}.`)
                          }
                          aria-label={`Restore ${p.name}`}
                        >
                          Restore
                        </button>
                      ) : (
                        <>
                          {p.isActive ? null : (
                            <button
                              type="button"
                              className={buttonClass}
                              onClick={() =>
                                void run(
                                  () => services.setActiveProject(p.workspaceId, p.id),
                                  `${p.name} is now the active project of ${p.workspaceName}.`,
                                )
                              }
                              aria-label={`Set ${p.name} as active project`}
                            >
                              Set active
                            </button>
                          )}
                          <select
                            aria-label={`Status of ${p.name}`}
                            className={controlClass}
                            value={p.status}
                            onChange={(e) =>
                              void run(
                                () =>
                                  services.setProjectStatus(p.id, e.target.value as ProjectStatus),
                                `${p.name} is now ${e.target.value}.`,
                              )
                            }
                          >
                            {PROJECT_STATUSES.filter((s) => s !== 'archived').map((s) => (
                              <option key={s} value={s}>
                                {statusLabel(s)}
                              </option>
                            ))}
                          </select>
                          <button
                            type="button"
                            className={buttonClass}
                            onClick={() => setDialog({ mode: 'edit', project: p })}
                            aria-label={`Edit ${p.name}`}
                          >
                            Edit
                          </button>
                          <button
                            type="button"
                            className={buttonClass}
                            onClick={() =>
                              void run(
                                () => services.setProjectStatus(p.id, 'archived'),
                                `Archived ${p.name}.`,
                              )
                            }
                            aria-label={`Archive ${p.name}`}
                          >
                            Archive
                          </button>
                        </>
                      )}
                      <button
                        type="button"
                        className={buttonClass}
                        onClick={() => setConfirmDelete(p)}
                        aria-label={`Delete ${p.name}`}
                      >
                        Delete
                      </button>
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </section>
        );
      })}

      {dialog ? (
        <ProjectDialog
          workspaces={workspaces}
          workspaceId={dialog.mode === 'create' ? dialog.workspaceId : undefined}
          project={dialog.mode === 'edit' ? dialog.project : undefined}
          onClose={() => setDialog(null)}
          onSaved={(saved) => {
            setDialog(null);
            setNotice({ kind: 'ok', text: `Saved ${saved.name}.` });
            void reload();
          }}
        />
      ) : null}

      {confirmDelete ? (
        <ConfirmDialog
          title="Delete project?"
          message={`"${confirmDelete.name}" will be removed from your projects. Its history stays in the database.`}
          confirmLabel="Delete project"
          onCancel={() => setConfirmDelete(null)}
          onConfirm={() => {
            const target = confirmDelete;
            setConfirmDelete(null);
            void run(() => services.deleteProject(target.id), `Deleted ${target.name}.`);
          }}
        />
      ) : null}
    </section>
  );
}
