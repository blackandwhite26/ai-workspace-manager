import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { describe, expect, it, vi } from 'vitest';
import { ServicesProvider } from '../../services/ServicesProvider';
import { fakeServices } from '../../services/testing';
import { ServiceError, type ProjectOverview, type Services } from '../../services/types';
import { ProjectDetailPage } from './ProjectDetailPage';

function renderAt(services: Services, projectId: string) {
  render(
    <MemoryRouter initialEntries={[`/projects/${projectId}`]}>
      <ServicesProvider services={services}>
        <Routes>
          <Route path="/projects/:projectId" element={<ProjectDetailPage />} />
          <Route path="/projects" element={<p>Projects list</p>} />
          <Route path="/workspaces/:workspaceId" element={<p>Workspace page</p>} />
        </Routes>
      </ServicesProvider>
    </MemoryRouter>,
  );
}

async function seeded() {
  const services = fakeServices();
  const ws = await services.registerWorkspace({
    name: 'Claude (work)',
    providerId: 'claude',
    chromeProfileDirectory: 'Default',
  });
  const project = await services.createProject({
    workspaceId: ws.id,
    name: 'Folya API',
    description: 'Billing API',
    priority: 'high',
    currentPhase: 'development',
    targetOn: '2027-01-15',
  });
  return { services, ws, project };
}

const richOverview = (base: ProjectOverview): ProjectOverview => ({
  ...base,
  sprint: {
    id: 's',
    number: 1,
    name: 'Sprint 1',
    goal: 'Ship invoices',
    startOn: '2026-11-02',
    endOn: '2026-11-13',
    totalTasks: 3,
    doneTasks: 2,
    completionPercent: 67,
  },
  tasks: { todo: 1, inProgress: 1, blocked: 1, done: 2, total: 5, open: 3 },
  nextAction: 'Fix rounding in invoice totals',
  lastSession: {
    startedAt: '2026-11-06T06:30:00.000Z',
    endedAt: '2026-11-06T08:00:00.000Z',
    summary: 'Reworked totals',
    nextAction: 'Fix rounding in invoice totals',
    durationSeconds: 5400,
  },
  repositoryPath: 'C:/code/folya',
});

describe('Project detail page', () => {
  it('shows the project, its workspace and honest empty states', async () => {
    const { services, ws, project } = await seeded();
    renderAt(services, project.id);

    expect(await screen.findByRole('heading', { name: /Folya API/ })).toBeInTheDocument();
    expect(screen.getByText('Active project')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Claude (work)' })).toHaveAttribute(
      'href',
      `/workspaces/${ws.id}`,
    );
    const status = within(screen.getByRole('region', { name: 'Status' }));
    expect(status.getByText(/Active · Development · High priority/)).toBeInTheDocument();
    expect(status.getByText('Billing API')).toBeInTheDocument();
    expect(screen.getByText(/No active sprint/)).toBeInTheDocument();
    expect(screen.getByText('No tasks yet.')).toBeInTheDocument();
    expect(screen.getByText('No finished sessions yet.')).toBeInTheDocument();
    expect(screen.getByText(/No Git repository linked/)).toBeInTheDocument();
    expect(screen.getByText(/Not set yet/)).toBeInTheDocument();
  });

  it('shows sprint progress, task counts, the last session and the next action', async () => {
    const { services, project } = await seeded();
    const base = await services.getProjectOverview(project.id);
    renderAt(
      { ...services, getProjectOverview: () => Promise.resolve(richOverview(base)) },
      project.id,
    );

    const bar = await screen.findByRole('progressbar', { name: 'Sprint completion' });
    expect(bar).toHaveAttribute('aria-valuenow', '67');
    expect(screen.getByText(/67% · 2 of 3 tasks done/)).toBeInTheDocument();
    expect(
      within(screen.getByRole('region', { name: 'Next action' })).getByText(
        'Fix rounding in invoice totals',
      ),
    ).toBeInTheDocument();
    const tasks = within(screen.getByRole('region', { name: 'Tasks' }));
    expect(tasks.getByText('In progress').previousSibling).toHaveTextContent('1');
    expect(tasks.getByText('3 open · 5 total')).toBeInTheDocument();
    const last = within(screen.getByRole('region', { name: 'Last session' }));
    expect(last.getByText(/1h 30m/)).toBeInTheDocument();
    expect(last.getByText('Reworked totals')).toBeInTheDocument();
    expect(screen.getByText('C:/code/folya')).toBeInTheDocument();
  });

  it('switches between Overview, Notes and History', async () => {
    const { services, project } = await seeded();
    renderAt(services, project.id);
    await screen.findByRole('heading', { name: /Folya API/ });
    await userEvent.click(screen.getByRole('tab', { name: 'History' }));
    const history = await screen.findByRole('list', { name: 'Project history' });
    const texts = within(history)
      .getAllByRole('listitem')
      .map((li) => li.textContent);
    expect(texts.some((t) => t?.includes('Project created'))).toBe(true);
    expect(texts.some((t) => t?.includes('first project of the workspace'))).toBe(true);

    await userEvent.click(screen.getByRole('tab', { name: 'Notes' }));
    expect(await screen.findByText(/No notes yet/)).toBeInTheDocument();
  });

  it('adds, edits and deletes notes, rendering Markdown safely', async () => {
    const { services, project } = await seeded();
    renderAt(services, project.id);
    await screen.findByRole('heading', { name: /Folya API/ });
    await userEvent.click(screen.getByRole('tab', { name: 'Notes' }));
    await screen.findByText(/No notes yet/);

    // validation first
    await userEvent.click(screen.getByRole('button', { name: 'Save note' }));
    expect(screen.getByRole('alert')).toHaveTextContent('Note must not be empty');

    await userEvent.selectOptions(screen.getByLabelText('Kind'), 'decision');
    await userEvent.type(
      screen.getByLabelText('New note (Markdown)'),
      '# Use SQLite{enter}{enter}- local first{enter}<script>alert(1)</script>',
    );
    await userEvent.click(screen.getByRole('button', { name: 'Save note' }));

    const note = await screen.findByRole('listitem', { name: 'Decision note' });
    expect(within(note).getByRole('heading', { name: 'Use SQLite' })).toBeInTheDocument();
    expect(within(note).getByText('local first')).toBeInTheDocument();
    expect(note.querySelector('script')).toBeNull();
    expect(note).toHaveTextContent('<script>alert(1)</script>');
    expect(screen.getByLabelText('New note (Markdown)')).toHaveValue('');

    await userEvent.click(within(note).getByRole('button', { name: 'Edit note' }));
    const field = within(note).getByLabelText('Note (Markdown)');
    await userEvent.clear(field);
    await userEvent.type(field, 'Changed my mind');
    await userEvent.selectOptions(within(note).getByLabelText('Kind'), 'blocker');
    await userEvent.click(within(note).getByRole('button', { name: 'Save changes' }));
    const edited = await screen.findByRole('listitem', { name: 'Blocker note' });
    expect(within(edited).getByText('Changed my mind')).toBeInTheDocument();

    await userEvent.click(within(edited).getByRole('button', { name: 'Delete note' }));
    await userEvent.click(
      within(screen.getByRole('dialog', { name: 'Delete note?' })).getByRole('button', {
        name: 'Cancel',
      }),
    );
    expect(screen.getByRole('listitem', { name: 'Blocker note' })).toBeInTheDocument();
    await userEvent.click(within(edited).getByRole('button', { name: 'Delete note' }));
    await userEvent.click(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Delete note' }),
    );
    await waitFor(() =>
      expect(screen.queryByRole('listitem', { name: 'Blocker note' })).not.toBeInTheDocument(),
    );
  });

  it('copies the handoff context to the clipboard', async () => {
    const user = userEvent.setup();
    const { services, project } = await seeded();
    renderAt(services, project.id);
    await user.click(await screen.findByRole('button', { name: 'Copy handoff context' }));
    expect(await screen.findByRole('status')).toHaveTextContent('Handoff context copied');
    expect(await navigator.clipboard.readText()).toContain('# Project handoff: Folya API');
  });

  it('falls back to a text box when the clipboard is refused', async () => {
    const user = userEvent.setup();
    const { services, project } = await seeded();
    vi.spyOn(navigator.clipboard, 'writeText').mockRejectedValue(new Error('denied'));
    renderAt(services, project.id);
    await user.click(await screen.findByRole('button', { name: 'Copy handoff context' }));
    const dialog = await screen.findByRole('dialog', { name: 'Copy handoff context' });
    expect(
      (within(dialog).getByLabelText('Handoff context') as HTMLTextAreaElement).value,
    ).toContain('# Project handoff: Folya API');
    await user.click(within(dialog).getByRole('button', { name: 'Close' }));
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  });

  it('reports a failure to build the handoff context', async () => {
    const { services, project } = await seeded();
    renderAt(
      {
        ...services,
        getHandoffContext: () => Promise.reject(new ServiceError('database', 'locked')),
      },
      project.id,
    );
    await userEvent.click(await screen.findByRole('button', { name: 'Copy handoff context' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('locked');
  });

  it('offers a way back when the project does not exist', async () => {
    renderAt(fakeServices(), 'nope');
    expect(await screen.findByRole('alert')).toHaveTextContent('project nope');
    expect(screen.getByRole('link', { name: 'Back to projects' })).toHaveAttribute(
      'href',
      '/projects',
    );
  });
});
