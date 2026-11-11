import { useCallback, useState } from 'react';
import { Link, useNavigate, useParams } from 'react-router';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { ConfirmDialog } from '../../components/ui/ConfirmDialog';
import { buttonClass } from '../../components/ui/classes';
import { useLoad } from '../../hooks/useLoad';
import { RegisterDialog } from '../profiles/RegisterDialog';
import { statusLabel } from '../projects/labels';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError } from '../../services/types';

export function WorkspaceDetailPage() {
  const { workspaceId = '' } = useParams();
  const services = useServices();
  const navigate = useNavigate();
  const load = useCallback(async () => {
    const [detail, providers, projects] = await Promise.all([
      services.getWorkspaceDetail(workspaceId),
      services.listProviders(),
      services.listProjects({ workspaceId }),
    ]);
    return { detail, providers, projects };
  }, [services, workspaceId]);
  const { state, reload } = useLoad(load);
  const [editing, setEditing] = useState(false);
  const [confirmArchive, setConfirmArchive] = useState(false);
  const [notice, setNotice] = useState<{ kind: 'ok' | 'error'; text: string } | null>(null);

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

  if (state.kind === 'loading') return <LoadingState label="Loading workspace" />;
  if (state.kind === 'error') {
    return (
      <ErrorState title="Could not load this workspace" message={state.error.message}>
        <Link to="/profiles" className={buttonClass}>
          Back to profiles
        </Link>
      </ErrorState>
    );
  }

  const { detail, providers, projects } = state.data;
  const w = detail.workspace;
  const providerName = providers.find((p) => p.id === w.providerId)?.name ?? w.providerId;

  return (
    <article aria-label={`Workspace ${w.name}`} className="space-y-4">
      <header className="flex flex-wrap items-start gap-3">
        <div className="min-w-0 flex-1">
          <p className="text-xs text-muted">
            <Link to="/profiles" className="hover:text-fg">
              Profiles
            </Link>
          </p>
          <h2 className="mt-1 flex items-center gap-2 text-lg font-semibold">
            <span className="truncate">{w.name}</span>
            <span
              className={`rounded border border-line px-1.5 py-0.5 text-xs font-normal ${w.isEnabled ? 'text-muted' : 'text-danger'}`}
            >
              {w.isEnabled ? 'Enabled' : 'Disabled'}
            </span>
          </h2>
          <p className="mt-1 text-muted">
            {providerName}
            {w.providerAccountLabel ? ` · ${w.providerAccountLabel}` : ''}
            {` · Chrome profile ${w.chromeProfileDirectory}`}
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          <button type="button" className={buttonClass} onClick={() => setEditing(true)}>
            Edit workspace
          </button>
          <button
            type="button"
            className={buttonClass}
            onClick={() =>
              void run(
                () => services.setWorkspaceEnabled(w.id, !w.isEnabled),
                w.isEnabled ? `${w.name} is disabled.` : `${w.name} is enabled.`,
              )
            }
          >
            {w.isEnabled ? 'Disable workspace' : 'Enable workspace'}
          </button>
          <button
            type="button"
            className={buttonClass}
            onClick={() => setConfirmArchive(true)}
            disabled={detail.hasRunningSession}
          >
            Archive workspace
          </button>
        </div>
      </header>

      {detail.hasRunningSession ? (
        <p className="text-muted">
          A session is running in this workspace. Stop it before archiving.
        </p>
      ) : null}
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

      <section aria-label="Projects" className="rounded-lg border border-line">
        <header className="flex items-center gap-3 border-b border-line bg-surface px-4 py-2">
          <h3 className="font-semibold">Projects</h3>
          <span className="text-xs text-muted">{detail.projectCount} in total</span>
          <Link to="/projects" className={`${buttonClass} ml-auto`}>
            Manage projects
          </Link>
        </header>
        {projects.length === 0 ? (
          <p className="px-4 py-6 text-center text-muted">
            No projects yet. Create one from the Projects page.
          </p>
        ) : (
          <ul>
            {projects.map((p) => (
              <li
                key={p.id}
                aria-label={p.name}
                className="flex flex-wrap items-center gap-3 border-b border-line px-4 py-3 last:border-0"
              >
                <div className="min-w-0 flex-1">
                  <Link to={`/projects/${p.id}`} className="font-medium hover:underline">
                    {p.name}
                  </Link>
                  {p.isActive ? (
                    <span className="ml-2 rounded bg-accent px-1.5 py-0.5 text-xs font-medium text-accent-fg">
                      Active project
                    </span>
                  ) : null}
                  {p.status !== 'active' ? (
                    <span className="ml-2 rounded border border-line px-1.5 py-0.5 text-xs text-muted">
                      {statusLabel(p.status)}
                    </span>
                  ) : null}
                  <p className="text-xs text-muted">
                    {p.openTasks} open {p.openTasks === 1 ? 'task' : 'tasks'}
                  </p>
                </div>
                {p.isActive ? null : (
                  <button
                    type="button"
                    className={buttonClass}
                    onClick={() =>
                      void run(
                        () => services.setActiveProject(w.id, p.id),
                        `${p.name} is now the active project.`,
                      )
                    }
                    aria-label={`Set ${p.name} as active project`}
                  >
                    Set active
                  </button>
                )}
              </li>
            ))}
          </ul>
        )}
      </section>

      {editing ? (
        <RegisterDialog
          profile={{
            directory: w.chromeProfileDirectory,
            displayName: w.chromeProfileName ?? w.name,
          }}
          providers={providers}
          workspace={w}
          onClose={() => setEditing(false)}
          onSaved={() => {
            setEditing(false);
            setNotice({ kind: 'ok', text: 'Workspace saved.' });
            void reload();
          }}
        />
      ) : null}

      {confirmArchive ? (
        <ConfirmDialog
          title="Archive workspace?"
          message={`"${w.name}" will be hidden from your lists. Its projects, sessions and history stay in the database, and the Chrome profile (${w.chromeProfileDirectory}) can be registered again.`}
          confirmLabel="Archive workspace"
          onCancel={() => setConfirmArchive(false)}
          onConfirm={() => {
            setConfirmArchive(false);
            setNotice(null);
            services.archiveWorkspace(w.id).then(
              () => navigate('/profiles'),
              (error: unknown) => setNotice({ kind: 'error', text: toServiceError(error).message }),
            );
          }}
        />
      ) : null}
    </article>
  );
}
