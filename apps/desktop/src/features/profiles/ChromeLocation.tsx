import { useId, useState, type FormEvent } from 'react';
import { buttonClass, inputClass, primaryButtonClass } from '../../components/ui/classes';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError, type ChromeStatus } from '../../services/types';

/** Lets the user point the app at a non-standard Chrome install or user data directory. */
export function ChromeLocation({
  status,
  onChanged,
}: {
  status: ChromeStatus;
  onChanged: () => void;
}) {
  const services = useServices();
  const ids = { exe: useId(), data: useId() };
  const [executable, setExecutable] = useState('');
  const [userDataDir, setUserDataDir] = useState('');
  const [loaded, setLoaded] = useState(false);
  const [message, setMessage] = useState<{ kind: 'ok' | 'error'; text: string } | null>(null);
  const hasProblem = Boolean(status.executableProblem ?? status.userDataProblem);

  async function loadCurrent(open: boolean) {
    if (!open || loaded) return;
    try {
      const paths = await services.getChromePaths();
      setExecutable(paths.executable ?? '');
      setUserDataDir(paths.userDataDir ?? '');
    } finally {
      setLoaded(true);
    }
  }

  async function save(event: FormEvent) {
    event.preventDefault();
    try {
      await services.setChromePaths({
        executable: executable || null,
        userDataDir: userDataDir || null,
      });
      setMessage({ kind: 'ok', text: 'Chrome location saved.' });
      onChanged();
    } catch (error) {
      setMessage({ kind: 'error', text: toServiceError(error).message });
    }
  }

  async function reset() {
    setExecutable('');
    setUserDataDir('');
    try {
      await services.setChromePaths({ executable: null, userDataDir: null });
      setMessage({ kind: 'ok', text: 'Using the automatically detected location.' });
      onChanged();
    } catch (error) {
      setMessage({ kind: 'error', text: toServiceError(error).message });
    }
  }

  return (
    <details
      open={hasProblem}
      onToggle={(e) => void loadCurrent((e.currentTarget as HTMLDetailsElement).open)}
      className="rounded-md border border-line bg-surface"
    >
      <summary className="cursor-pointer px-3 py-2 text-muted hover:text-fg">
        Chrome location
      </summary>
      <form onSubmit={save} className="space-y-3 border-t border-line p-3">
        <div>
          <label htmlFor={ids.exe} className="mb-1 block text-xs text-muted">
            Chrome executable
          </label>
          <input
            id={ids.exe}
            className={inputClass}
            value={executable}
            onChange={(e) => setExecutable(e.target.value)}
            placeholder={status.executable?.path ?? 'Detected automatically'}
          />
        </div>
        <div>
          <label htmlFor={ids.data} className="mb-1 block text-xs text-muted">
            User data directory
          </label>
          <input
            id={ids.data}
            className={inputClass}
            value={userDataDir}
            onChange={(e) => setUserDataDir(e.target.value)}
            placeholder={status.userDataDir?.path ?? 'Detected automatically'}
          />
        </div>
        <div className="flex items-center gap-2">
          <button type="submit" className={primaryButtonClass}>
            Save location
          </button>
          <button type="button" className={buttonClass} onClick={() => void reset()}>
            Use automatic detection
          </button>
          {message ? (
            <span
              role={message.kind === 'error' ? 'alert' : 'status'}
              className={message.kind === 'error' ? 'text-danger' : 'text-muted'}
            >
              {message.text}
            </span>
          ) : null}
        </div>
      </form>
    </details>
  );
}
