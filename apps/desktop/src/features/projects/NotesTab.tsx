import { NOTE_KINDS, noteBodySchema, type NoteKind } from '@awm/shared-validation';
import { useCallback, useId, useState, type FormEvent } from 'react';
import { ErrorState } from '../../components/feedback/ErrorState';
import { LoadingState } from '../../components/feedback/LoadingState';
import { ConfirmDialog } from '../../components/ui/ConfirmDialog';
import {
  buttonClass,
  controlClass,
  inputClass,
  primaryButtonClass,
} from '../../components/ui/classes';
import { useLoad } from '../../hooks/useLoad';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError, type Note } from '../../services/types';
import { formatDateTime } from './format';
import { Markdown } from './Markdown';

const kindLabel = (k: NoteKind) => k.charAt(0).toUpperCase() + k.slice(1);

interface NoteFormProps {
  initial?: Note;
  submitLabel: string;
  onSubmit: (kind: NoteKind, body: string) => Promise<void>;
  onCancel?: () => void;
}

function NoteForm({ initial, submitLabel, onSubmit, onCancel }: NoteFormProps) {
  const ids = { kind: useId(), body: useId() };
  const [kind, setKind] = useState<NoteKind>(initial?.kind ?? 'note');
  const [body, setBody] = useState(initial?.bodyMd ?? '');
  const [error, setError] = useState<string | null>(null);

  async function submit(event: FormEvent) {
    event.preventDefault();
    const parsed = noteBodySchema.safeParse(body);
    if (!parsed.success) {
      setError(parsed.error.issues[0]?.message ?? 'Invalid note');
      return;
    }
    setError(null);
    try {
      await onSubmit(kind, body);
      if (!initial) setBody('');
    } catch (e) {
      setError(toServiceError(e).message);
    }
  }

  return (
    <form onSubmit={submit} noValidate className="space-y-2">
      <div className="flex items-end gap-3">
        <div>
          <label htmlFor={ids.kind} className="mb-1 block text-xs text-muted">
            Kind
          </label>
          <select
            id={ids.kind}
            className={controlClass}
            value={kind}
            onChange={(e) => setKind(e.target.value as NoteKind)}
          >
            {NOTE_KINDS.map((k) => (
              <option key={k} value={k}>
                {kindLabel(k)}
              </option>
            ))}
          </select>
        </div>
      </div>
      <div>
        <label htmlFor={ids.body} className="mb-1 block text-xs text-muted">
          {initial ? 'Note (Markdown)' : 'New note (Markdown)'}
        </label>
        <textarea
          id={ids.body}
          rows={4}
          className={inputClass}
          value={body}
          onChange={(e) => setBody(e.target.value)}
          aria-invalid={error ? true : undefined}
          aria-describedby={error ? `${ids.body}-error` : undefined}
        />
        {error ? (
          <p id={`${ids.body}-error`} role="alert" className="mt-1 text-xs text-danger">
            {error}
          </p>
        ) : null}
      </div>
      <div className="flex gap-2">
        <button type="submit" className={primaryButtonClass}>
          {submitLabel}
        </button>
        {onCancel ? (
          <button type="button" className={buttonClass} onClick={onCancel}>
            Cancel
          </button>
        ) : null}
      </div>
    </form>
  );
}

export function NotesTab({ projectId }: { projectId: string }) {
  const services = useServices();
  const load = useCallback(() => services.listNotes(projectId), [services, projectId]);
  const { state, reload } = useLoad(load);
  const [editing, setEditing] = useState<string | null>(null);
  const [deleting, setDeleting] = useState<Note | null>(null);
  const [actionError, setActionError] = useState<string | null>(null);

  if (state.kind === 'loading') return <LoadingState label="Loading notes" />;
  if (state.kind === 'error')
    return <ErrorState title="Could not load notes" message={state.error.message} />;

  return (
    <div className="space-y-4">
      <NoteForm
        submitLabel="Save note"
        onSubmit={async (kind, bodyMd) => {
          await services.createNote(projectId, { kind, bodyMd });
          await reload();
        }}
      />
      {actionError ? (
        <p role="alert" className="text-danger">
          {actionError}
        </p>
      ) : null}

      {state.data.length === 0 ? (
        <p className="text-muted">
          No notes yet. Use notes for decisions, blockers and handoff text for your next AI
          conversation.
        </p>
      ) : (
        <ul className="space-y-3">
          {state.data.map((n) => (
            <li
              key={n.id}
              aria-label={`${kindLabel(n.kind)} note`}
              className="rounded-lg border border-line bg-surface p-4"
            >
              {editing === n.id ? (
                <NoteForm
                  initial={n}
                  submitLabel="Save changes"
                  onCancel={() => setEditing(null)}
                  onSubmit={async (kind, bodyMd) => {
                    await services.updateNote(n.id, { kind, bodyMd });
                    setEditing(null);
                    await reload();
                  }}
                />
              ) : (
                <>
                  <div className="mb-2 flex items-center gap-2">
                    <span className="rounded border border-line px-1.5 py-0.5 text-xs text-muted">
                      {kindLabel(n.kind)}
                    </span>
                    <span className="text-xs text-muted">
                      Updated {formatDateTime(n.updatedAt)}
                    </span>
                    <span className="ml-auto flex gap-2">
                      <button
                        type="button"
                        className={buttonClass}
                        onClick={() => setEditing(n.id)}
                      >
                        Edit note
                      </button>
                      <button type="button" className={buttonClass} onClick={() => setDeleting(n)}>
                        Delete note
                      </button>
                    </span>
                  </div>
                  <Markdown>{n.bodyMd}</Markdown>
                </>
              )}
            </li>
          ))}
        </ul>
      )}

      {deleting ? (
        <ConfirmDialog
          title="Delete note?"
          message="This note will be permanently deleted. This cannot be undone."
          confirmLabel="Delete note"
          onCancel={() => setDeleting(null)}
          onConfirm={() => {
            const target = deleting;
            setDeleting(null);
            setActionError(null);
            services
              .deleteNote(target.id)
              .then(reload, (e: unknown) => setActionError(toServiceError(e).message));
          }}
        />
      ) : null}
    </div>
  );
}
