import { useEffect, useState } from 'react';
import { useServices } from '../../services/ServicesProvider';
import { ServiceError, toServiceError, type AppInfo } from '../../services/types';

type State =
  { kind: 'loading' } | { kind: 'ready'; info: AppInfo } | { kind: 'error'; error: ServiceError };

/** Small footer line proving the UI can reach the native side and the database. */
export function AppStatus() {
  const { getAppInfo } = useServices();
  const [state, setState] = useState<State>({ kind: 'loading' });

  useEffect(() => {
    let cancelled = false;
    getAppInfo().then(
      (info) => !cancelled && setState({ kind: 'ready', info }),
      (error: unknown) => !cancelled && setState({ kind: 'error', error: toServiceError(error) }),
    );
    return () => {
      cancelled = true;
    };
  }, [getAppInfo]);

  if (state.kind === 'loading') return <p className="text-xs text-muted">Starting…</p>;
  if (state.kind === 'error') {
    return (
      <p role="alert" className="text-xs text-danger" title={state.error.message}>
        Database unavailable ({state.error.code})
      </p>
    );
  }
  const { appVersion, schemaVersion } = state.info;
  const text = schemaVersion === 0 ? 'Browser preview' : `v${appVersion} · DB v${schemaVersion}`;
  return (
    <p className="text-xs text-muted" title={state.info.databasePath || undefined}>
      {text}
    </p>
  );
}
