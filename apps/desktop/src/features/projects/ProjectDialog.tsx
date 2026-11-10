import {
  PHASES,
  PRIORITIES,
  createProjectInputSchema,
  updateProjectInputSchema,
  type Phase,
  type Priority,
} from '@awm/shared-validation';
import { useId, useState, type FormEvent } from 'react';
import { Modal } from '../../components/ui/Modal';
import { buttonClass, inputClass, primaryButtonClass } from '../../components/ui/classes';
import { useServices } from '../../services/ServicesProvider';
import { toServiceError, type Project, type Workspace } from '../../services/types';
import { phaseLabel, priorityLabel } from './labels';

interface ProjectDialogProps {
  workspaces: Workspace[];
  /** Workspace preselected when creating. */
  workspaceId: string | undefined;
  /** Present when editing. */
  project: Project | undefined;
  onClose: () => void;
  onSaved: (project: Project) => void;
}

type Errors = Partial<
  Record<'workspace' | 'name' | 'description' | 'startedOn' | 'targetOn' | 'form', string>
>;

export function ProjectDialog({
  workspaces,
  workspaceId,
  project,
  onClose,
  onSaved,
}: ProjectDialogProps) {
  const services = useServices();
  const ids = {
    workspace: useId(),
    name: useId(),
    description: useId(),
    priority: useId(),
    phase: useId(),
    started: useId(),
    target: useId(),
  };
  const editing = project !== undefined;
  const [workspace, setWorkspace] = useState(
    project?.workspaceId ?? workspaceId ?? workspaces[0]?.id ?? '',
  );
  const [name, setName] = useState(project?.name ?? '');
  const [description, setDescription] = useState(project?.description ?? '');
  const [priority, setPriority] = useState<Priority>(project?.priority ?? 'medium');
  const [phase, setPhase] = useState<Phase>(project?.currentPhase ?? 'planning');
  const [startedOn, setStartedOn] = useState(project?.startedOn ?? '');
  const [targetOn, setTargetOn] = useState(project?.targetOn ?? '');
  const [errors, setErrors] = useState<Errors>({});
  const [saving, setSaving] = useState(false);

  async function submit(event: FormEvent) {
    event.preventDefault();
    const fields = { name, description, priority, currentPhase: phase, startedOn, targetOn };
    const parsed = editing
      ? updateProjectInputSchema.safeParse(fields)
      : createProjectInputSchema.safeParse({ ...fields, workspaceId: workspace });
    const next: Errors = {};
    if (!parsed.success) {
      for (const issue of parsed.error.issues) {
        const key = String(issue.path[0] ?? 'form');
        const field = key === 'workspaceId' ? 'workspace' : key;
        if (!(field in next)) (next as Record<string, string>)[field] = issue.message;
      }
    } else if (startedOn && targetOn && targetOn < startedOn) {
      next.targetOn = 'Target date must not be before the start date';
    }
    setErrors(next);
    if (Object.keys(next).length > 0) return;

    setSaving(true);
    try {
      const saved = project
        ? await services.updateProject(project.id, {
            name,
            description,
            priority,
            currentPhase: phase,
            startedOn,
            targetOn,
          })
        : await services.createProject({
            workspaceId: workspace,
            name,
            description,
            priority,
            currentPhase: phase,
            startedOn,
            targetOn,
          });
      onSaved(saved);
    } catch (error) {
      setErrors({ form: toServiceError(error).message });
      setSaving(false);
    }
  }

  const err = (field: keyof Errors, id: string) =>
    errors[field] ? (
      <p id={`${id}-error`} className="mt-1 text-xs text-danger">
        {errors[field]}
      </p>
    ) : null;
  const invalid = (field: keyof Errors, id: string) =>
    errors[field] ? { 'aria-invalid': true as const, 'aria-describedby': `${id}-error` } : {};

  return (
    <Modal title={editing ? 'Edit project' : 'New project'} onClose={onClose}>
      <form onSubmit={submit} noValidate className="mt-4 space-y-3">
        {editing ? null : (
          <div>
            <label htmlFor={ids.workspace} className="mb-1 block text-xs text-muted">
              Workspace
            </label>
            <select
              id={ids.workspace}
              className={inputClass}
              value={workspace}
              onChange={(e) => setWorkspace(e.target.value)}
              {...invalid('workspace', ids.workspace)}
            >
              {workspaces.map((w) => (
                <option key={w.id} value={w.id}>
                  {w.name}
                </option>
              ))}
            </select>
            {err('workspace', ids.workspace)}
          </div>
        )}
        <div>
          <label htmlFor={ids.name} className="mb-1 block text-xs text-muted">
            Project name
          </label>
          <input
            id={ids.name}
            className={inputClass}
            value={name}
            onChange={(e) => setName(e.target.value)}
            {...invalid('name', ids.name)}
          />
          {err('name', ids.name)}
        </div>
        <div>
          <label htmlFor={ids.description} className="mb-1 block text-xs text-muted">
            Description (optional)
          </label>
          <textarea
            id={ids.description}
            rows={3}
            className={inputClass}
            value={description}
            onChange={(e) => setDescription(e.target.value)}
            {...invalid('description', ids.description)}
          />
          {err('description', ids.description)}
        </div>
        <div className="grid grid-cols-2 gap-3">
          <div>
            <label htmlFor={ids.priority} className="mb-1 block text-xs text-muted">
              Priority
            </label>
            <select
              id={ids.priority}
              className={inputClass}
              value={priority}
              onChange={(e) => setPriority(e.target.value as Priority)}
            >
              {PRIORITIES.map((p) => (
                <option key={p} value={p}>
                  {priorityLabel(p)}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor={ids.phase} className="mb-1 block text-xs text-muted">
              Development phase
            </label>
            <select
              id={ids.phase}
              className={inputClass}
              value={phase}
              onChange={(e) => setPhase(e.target.value as Phase)}
            >
              {PHASES.map((p) => (
                <option key={p} value={p}>
                  {phaseLabel(p)}
                </option>
              ))}
            </select>
          </div>
          <div>
            <label htmlFor={ids.started} className="mb-1 block text-xs text-muted">
              Start date
            </label>
            <input
              id={ids.started}
              type="date"
              className={inputClass}
              value={startedOn}
              onChange={(e) => setStartedOn(e.target.value)}
              {...invalid('startedOn', ids.started)}
            />
            {err('startedOn', ids.started)}
          </div>
          <div>
            <label htmlFor={ids.target} className="mb-1 block text-xs text-muted">
              Target date
            </label>
            <input
              id={ids.target}
              type="date"
              className={inputClass}
              value={targetOn}
              onChange={(e) => setTargetOn(e.target.value)}
              {...invalid('targetOn', ids.target)}
            />
            {err('targetOn', ids.target)}
          </div>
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
            {editing ? 'Save' : 'Create project'}
          </button>
        </div>
      </form>
    </Modal>
  );
}
