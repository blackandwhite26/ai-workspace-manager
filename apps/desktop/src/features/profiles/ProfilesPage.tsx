import { RefreshCw } from 'lucide-react';
import { useId, useMemo, useState } from 'react';
import { Link } from 'react-router';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { buttonClass, inputClass } from '../../components/ui/classes';
import { useServices } from '../../services/ServicesProvider';
import {
  toServiceError,
  type ChromeProfileEntry,
  type Provider,
  type Workspace,
} from '../../services/types';
import { Avatar } from './Avatar';
import { ChromeLocation } from './ChromeLocation';
import { RegisterDialog } from './RegisterDialog';
import { useProfilesData } from './useProfilesData';

type Notice = { kind: 'ok' | 'error'; text: string } | null;

export function ProfilesPage() {
  const services = useServices();
  const { state, refreshing, reload } = useProfilesData();
  const [query, setQuery] = useState('');
  const [providerFilter, setProviderFilter] = useState('all');
  const [dialog, setDialog] = useState<ChromeProfileEntry | null>(null);
  const [notice, setNotice] = useState<Notice>(null);
  const searchId = useId();
  const filterId = useId();

  const providers = state.kind === 'ready' ? state.providers : [];
  const providerName = useMemo(() => new Map(providers.map((p) => [p.id, p.name])), [providers]);

  if (state.kind === 'loading') return <LoadingState label="Looking for Chrome profiles" />;
  if (state.kind === 'error') {
    return (
      <ErrorState title="Could not load profiles" message={state.error.message}>
        <button type="button" className={buttonClass} onClick={() => void reload()}>
          Try again
        </button>
      </ErrorState>
    );
  }

  const { status, workspaces } = state;
  const chromeReady = status.executable !== null;
  const needle = query.trim().toLowerCase();
  const rows = status.profiles.filter((p) => {
    if (providerFilter !== 'all' && p.workspace?.providerId !== providerFilter) return false;
    if (!needle) return true;
    return [p.displayName, p.directory, p.userName ?? '', p.workspace?.name ?? ''].some((t) =>
      t.toLowerCase().includes(needle),
    );
  });
  const registeredCount = status.profiles.filter((p) => p.workspace).length;

  async function open(profile: ChromeProfileEntry) {
    setNotice(null);
    try {
      await services.launchChromeProfile(profile.directory);
      setNotice({
        kind: 'ok',
        text: `Opened ${profile.workspace?.name ?? profile.displayName} (${profile.directory}).`,
      });
    } catch (error) {
      setNotice({ kind: 'error', text: toServiceError(error).message });
    }
  }

  const editing: Workspace | undefined = dialog?.workspace
    ? workspaces.find((w) => w.id === dialog.workspace?.id)
    : undefined;

  return (
    <section aria-label="Chrome profiles" className="space-y-4">
      {status.executableProblem ? (
        <p role="alert" className="rounded-md border border-line bg-surface p-3 text-danger">
          {status.executableProblem.message}
        </p>
      ) : null}
      {status.userDataProblem ? (
        <p role="alert" className="rounded-md border border-line bg-surface p-3 text-danger">
          {status.userDataProblem.message}
        </p>
      ) : null}
      {status.warnings.length > 0 ? (
        <ul className="space-y-1 text-xs text-muted">
          {status.warnings.map((w) => (
            <li key={w}>{w}</li>
          ))}
        </ul>
      ) : null}

      <ChromeLocation status={status} onChanged={() => void reload()} />

      <div className="flex flex-wrap items-end gap-3">
        <div>
          <label htmlFor={searchId} className="mb-1 block text-xs text-muted">
            Search profiles
          </label>
          <input
            id={searchId}
            className={`${inputClass} w-64`}
            value={query}
            onChange={(e) => setQuery(e.target.value)}
            placeholder="Name, profile or account"
          />
        </div>
        <div>
          <label htmlFor={filterId} className="mb-1 block text-xs text-muted">
            Provider
          </label>
          <select
            id={filterId}
            className={inputClass}
            value={providerFilter}
            onChange={(e) => setProviderFilter(e.target.value)}
          >
            <option value="all">All providers</option>
            {providers.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
        </div>
        <button
          type="button"
          className={buttonClass}
          onClick={() => void reload()}
          disabled={refreshing}
        >
          <RefreshCw aria-hidden="true" className={`size-4 ${refreshing ? 'animate-spin' : ''}`} />
          Refresh
        </button>
        <p className="ml-auto text-muted">
          {status.profiles.length} {status.profiles.length === 1 ? 'profile' : 'profiles'},{' '}
          {registeredCount} registered
        </p>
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

      {status.profiles.length === 0 ? (
        <div className="rounded-lg border border-dashed border-line p-8 text-center">
          <h2 className="font-semibold">No Chrome profiles found</h2>
          <p className="mt-1 text-muted">Check the Chrome location above, then refresh.</p>
          <button type="button" className={`${buttonClass} mt-4`} onClick={() => void reload()}>
            Refresh
          </button>
        </div>
      ) : (
        <div className="overflow-x-auto rounded-lg border border-line">
          <table className="w-full min-w-[720px] text-left">
            <thead className="border-b border-line bg-surface text-xs text-muted">
              <tr>
                <th scope="col" className="w-12 px-3 py-2">
                  <span className="sr-only">Avatar</span>
                </th>
                <th scope="col" className="px-3 py-2">
                  Workspace
                </th>
                <th scope="col" className="px-3 py-2">
                  Provider
                </th>
                <th scope="col" className="px-3 py-2">
                  Chrome profile
                </th>
                <th scope="col" className="px-3 py-2">
                  Status
                </th>
                <th scope="col" className="px-3 py-2 text-right">
                  Actions
                </th>
              </tr>
            </thead>
            <tbody>
              {rows.map((p) => (
                <ProfileRow
                  key={p.directory}
                  profile={p}
                  providerName={providerName}
                  chromeReady={chromeReady}
                  onOpen={() => void open(p)}
                  onRegister={() => setDialog(p)}
                />
              ))}
              {rows.length === 0 ? (
                <tr>
                  <td colSpan={6} className="px-3 py-6 text-center text-muted">
                    No profiles match your filters.
                  </td>
                </tr>
              ) : null}
            </tbody>
          </table>
        </div>
      )}

      {status.missingProfiles.length > 0 ? (
        <div
          role="region"
          aria-label="Missing profiles"
          className="rounded-lg border border-line bg-surface p-4"
        >
          <h2 className="font-semibold text-danger">Chrome profile no longer exists</h2>
          <ul className="mt-2 space-y-1 text-muted">
            {status.missingProfiles.map((m) => (
              <li key={m.workspaceId}>
                {m.workspaceName} <span className="text-xs">({m.chromeProfileDirectory})</span>
              </li>
            ))}
          </ul>
        </div>
      ) : null}

      {dialog ? (
        <RegisterDialog
          profile={dialog}
          providers={providers}
          workspace={editing}
          onClose={() => setDialog(null)}
          onSaved={() => {
            setDialog(null);
            void reload();
          }}
        />
      ) : null}
    </section>
  );
}

function ProfileRow(props: {
  profile: ChromeProfileEntry;
  providerName: Map<string, string>;
  chromeReady: boolean;
  onOpen: () => void;
  onRegister: () => void;
}) {
  const { profile: p, providerName, chromeReady } = props;
  const registered = p.workspace !== null;
  const canOpen = chromeReady && p.existsOnDisk;
  const status = !p.existsOnDisk ? 'Profile missing' : registered ? 'Registered' : 'Not registered';

  return (
    <tr
      aria-label={`${p.displayName} (${p.directory})`}
      className="border-b border-line last:border-0"
    >
      <td className="px-3 py-2">
        <Avatar name={p.displayName} index={p.avatarIndex} />
      </td>
      <td className="px-3 py-2">{p.workspace?.name ?? <span className="text-muted">—</span>}</td>
      <td className="px-3 py-2">
        {p.workspace ? (
          (providerName.get(p.workspace.providerId) ?? p.workspace.providerId)
        ) : (
          <span className="text-muted">—</span>
        )}
      </td>
      <td className="px-3 py-2">
        <div>{p.displayName}</div>
        <div className="text-xs text-muted">
          {p.directory}
          {p.duplicateDisplayName ? ' · same name as another profile' : ''}
          {p.userName ? ` · ${p.userName}` : ''}
        </div>
      </td>
      <td className="px-3 py-2">
        <span className={!p.existsOnDisk ? 'text-danger' : registered ? 'text-fg' : 'text-muted'}>
          {status}
        </span>
      </td>
      <td className="px-3 py-2">
        <div className="flex justify-end gap-2">
          <button
            type="button"
            className={buttonClass}
            disabled={!canOpen}
            onClick={props.onOpen}
            aria-label={`Open Chrome for ${p.workspace?.name ?? p.displayName} (${p.directory})`}
          >
            Open Chrome
          </button>
          {p.workspace ? (
            <Link
              to={`/workspaces/${p.workspace.id}`}
              className={buttonClass}
              aria-label={`View workspace ${p.workspace.name}`}
            >
              View workspace
            </Link>
          ) : null}
          <button
            type="button"
            className={buttonClass}
            onClick={props.onRegister}
            aria-label={`${registered ? 'Edit' : 'Register'} ${p.workspace?.name ?? p.displayName} (${p.directory})`}
          >
            {registered ? 'Edit' : 'Register'}
          </button>
        </div>
      </td>
    </tr>
  );
}

export type { Provider };
