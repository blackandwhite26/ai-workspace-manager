import { entityNameSchema } from '@awm/shared-validation';
import { useId, useState, type FormEvent } from 'react';
import { Modal } from '../../components/ui/Modal';
import { buttonClass, inputClass, primaryButtonClass } from '../../components/ui/classes';
import { useServices } from '../../services/ServicesProvider';
import {
  toServiceError,
  type ChromeProfileEntry,
  type Provider,
  type Workspace,
} from '../../services/types';

interface RegisterDialogProps {
  profile: Pick<ChromeProfileEntry, 'directory' | 'displayName'>;
  providers: Provider[];
  /** Present when editing an existing workspace. */
  workspace: Workspace | undefined;
  onClose: () => void;
  onSaved: () => void;
}

export function RegisterDialog({
  profile,
  providers,
  workspace,
  onClose,
  onSaved,
}: RegisterDialogProps) {
  const services = useServices();
  const ids = { name: useId(), provider: useId(), label: useId() };
  const editing = workspace !== undefined;
  const [name, setName] = useState(workspace?.name ?? profile.displayName);
  const [providerId, setProviderId] = useState(workspace?.providerId ?? '');
  const [label, setLabel] = useState(workspace?.providerAccountLabel ?? '');
  const [errors, setErrors] = useState<{ name?: string; provider?: string; form?: string }>({});
  const [saving, setSaving] = useState(false);

  async function submit(event: FormEvent) {
    event.preventDefault();
    const nameResult = entityNameSchema.safeParse(name);
    const next: typeof errors = {};
    if (!nameResult.success) next.name = nameResult.error.issues[0]?.message ?? 'Invalid name';
    if (!providerId) next.provider = 'Choose a provider';
    setErrors(next);
    if (next.name || next.provider) return;

    setSaving(true);
    try {
      if (workspace) {
        await services.updateWorkspace(workspace.id, {
          name,
          providerId,
          accountLabel: label || null,
        });
      } else {
        await services.registerWorkspace({
          name,
          providerId,
          chromeProfileDirectory: profile.directory,
          chromeProfileName: profile.displayName,
          accountLabel: label || null,
        });
      }
      onSaved();
    } catch (error) {
      setErrors({ form: toServiceError(error).message });
      setSaving(false);
    }
  }

  return (
    <Modal title={editing ? 'Edit workspace' : 'Register workspace'} onClose={onClose}>
      <p className="mt-1 text-muted">
        Chrome profile: {profile.displayName} <span className="text-xs">({profile.directory})</span>
      </p>
      <form onSubmit={submit} noValidate className="mt-4 space-y-3">
        <div>
          <label htmlFor={ids.name} className="mb-1 block text-xs text-muted">
            Workspace name
          </label>
          <input
            id={ids.name}
            className={inputClass}
            value={name}
            onChange={(e) => setName(e.target.value)}
            aria-invalid={errors.name ? true : undefined}
            aria-describedby={errors.name ? `${ids.name}-error` : undefined}
          />
          {errors.name ? (
            <p id={`${ids.name}-error`} className="mt-1 text-xs text-danger">
              {errors.name}
            </p>
          ) : null}
        </div>
        <div>
          <label htmlFor={ids.provider} className="mb-1 block text-xs text-muted">
            AI provider
          </label>
          <select
            id={ids.provider}
            className={inputClass}
            value={providerId}
            onChange={(e) => setProviderId(e.target.value)}
            aria-invalid={errors.provider ? true : undefined}
            aria-describedby={errors.provider ? `${ids.provider}-error` : undefined}
          >
            <option value="">Choose a provider…</option>
            {providers.map((p) => (
              <option key={p.id} value={p.id}>
                {p.name}
              </option>
            ))}
          </select>
          {errors.provider ? (
            <p id={`${ids.provider}-error`} className="mt-1 text-xs text-danger">
              {errors.provider}
            </p>
          ) : null}
        </div>
        <div>
          <label htmlFor={ids.label} className="mb-1 block text-xs text-muted">
            Account label (optional)
          </label>
          <input
            id={ids.label}
            className={inputClass}
            value={label}
            onChange={(e) => setLabel(e.target.value)}
          />
        </div>
        {errors.form ? (
          <p role="alert" className="text-sm text-danger">
            {errors.form}
          </p>
        ) : null}
        <div className="flex justify-end gap-2 pt-2">
          <button type="button" className={buttonClass} onClick={onClose}>
            Cancel
          </button>
          <button type="submit" className={primaryButtonClass} disabled={saving}>
            {editing ? 'Save' : 'Register'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
