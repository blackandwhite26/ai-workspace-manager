import type { ReactNode } from 'react';
import type { ProjectOverview } from '../../services/types';
import { formatDate, formatDateTime, formatDuration } from './format';
import { phaseLabel, priorityLabel, statusLabel } from './labels';

function Card({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section aria-label={title} className="rounded-lg border border-line bg-surface p-4">
      <h3 className="mb-2 text-xs font-medium uppercase tracking-wide text-muted">{title}</h3>
      {children}
    </section>
  );
}

export function OverviewTab({ overview: o }: { overview: ProjectOverview }) {
  const p = o.project;
  const t = o.tasks;
  return (
    <div className="grid gap-4 md:grid-cols-2">
      <Card title="Status">
        <p>
          {statusLabel(p.status)} · {p.currentPhase ? phaseLabel(p.currentPhase) : 'No phase set'} ·{' '}
          {priorityLabel(p.priority)} priority
        </p>
        {p.description ? (
          <p className="mt-2 whitespace-pre-wrap text-muted">{p.description}</p>
        ) : null}
        <p className="mt-2 text-xs text-muted">
          {p.startedOn ? `Started ${formatDate(p.startedOn)}` : 'No start date'}
          {p.targetOn ? ` · Target ${formatDate(p.targetOn)}` : ''}
        </p>
      </Card>

      <Card title="Next action">
        {o.nextAction ? (
          <p>{o.nextAction}</p>
        ) : (
          <p className="text-muted">
            Not set yet. It is taken from the summary of your last session.
          </p>
        )}
      </Card>

      <Card title="Current sprint">
        {o.sprint ? (
          <div>
            <p className="font-medium">{o.sprint.name}</p>
            {o.sprint.goal ? <p className="text-muted">{o.sprint.goal}</p> : null}
            <div
              role="progressbar"
              aria-label="Sprint completion"
              aria-valuemin={0}
              aria-valuemax={100}
              aria-valuenow={o.sprint.completionPercent}
              className="mt-3 h-2 overflow-hidden rounded bg-surface-2"
            >
              <div
                className="h-full bg-accent"
                style={{ width: `${o.sprint.completionPercent}%` }}
              />
            </div>
            <p className="mt-1 text-xs text-muted">
              {o.sprint.completionPercent}% · {o.sprint.doneTasks} of {o.sprint.totalTasks} tasks
              done
              {o.sprint.startOn && o.sprint.endOn
                ? ` · ${formatDate(o.sprint.startOn)} to ${formatDate(o.sprint.endOn)}`
                : ''}
            </p>
          </div>
        ) : (
          <p className="text-muted">No active sprint. Sprints are planned in the next release.</p>
        )}
      </Card>

      <Card title="Tasks">
        {t.total === 0 ? (
          <p className="text-muted">No tasks yet.</p>
        ) : (
          <dl className="grid grid-cols-4 gap-2 text-center">
            {(
              [
                ['To do', t.todo],
                ['In progress', t.inProgress],
                ['Blocked', t.blocked],
                ['Done', t.done],
              ] as const
            ).map(([label, n]) => (
              <div key={label}>
                <dd className="text-lg font-semibold">{n}</dd>
                <dt className="text-xs text-muted">{label}</dt>
              </div>
            ))}
          </dl>
        )}
        <p className="mt-2 text-xs text-muted">
          {t.open} open · {t.total} total
        </p>
      </Card>

      <Card title="Last session">
        {o.lastSession ? (
          <div>
            <p>
              {formatDateTime(o.lastSession.endedAt)} ·{' '}
              {formatDuration(o.lastSession.durationSeconds)}
            </p>
            {o.lastSession.summary ? (
              <p className="mt-1 text-muted">{o.lastSession.summary}</p>
            ) : null}
          </div>
        ) : (
          <p className="text-muted">No finished sessions yet.</p>
        )}
      </Card>

      <Card title="Repository">
        {o.repositoryPath ? (
          <p className="break-all">{o.repositoryPath}</p>
        ) : (
          <p className="text-muted">
            No Git repository linked. Linking arrives with the Git integration.
          </p>
        )}
      </Card>
    </div>
  );
}
