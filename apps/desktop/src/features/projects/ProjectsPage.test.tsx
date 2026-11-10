import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { describe, expect, it, vi } from 'vitest';
import { ServicesProvider } from '../../services/ServicesProvider';
import { fakeServices } from '../../services/testing';
import { ServiceError, type Services } from '../../services/types';
import { ProjectsPage } from './ProjectsPage';

function renderPage(services: Services) {
  render(
    <MemoryRouter>
      <ServicesProvider services={services}>
        <ProjectsPage />
      </ServicesProvider>
    </MemoryRouter>,
  );
}

async function seeded() {
  const services = fakeServices();
  const claude = await services.registerWorkspace({
    name: 'Claude (work)',
    providerId: 'claude',
    chromeProfileDirectory: 'Default',
  });
  const chatgpt = await services.registerWorkspace({
    name: 'ChatGPT',
    providerId: 'chatgpt',
    chromeProfileDirectory: 'Profile 1',
  });
  return { services, claude, chatgpt };
}

const section = (name: string) =>
  within(screen.getByRole('region', { name: `Projects in ${name}` }));
const item = (name: string) => within(screen.getByRole('listitem', { name }));

async function createViaUi(workspace: string, name: string) {
  await userEvent.click(screen.getByRole('button', { name: `New project in ${workspace}` }));
  const dialog = screen.getByRole('dialog', { name: 'New project' });
  await userEvent.type(within(dialog).getByLabelText('Project name'), name);
  await userEvent.click(within(dialog).getByRole('button', { name: 'Create project' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
}

describe('Projects page', () => {
  it('sends people without a workspace to the Profiles page', async () => {
    renderPage(fakeServices());
    expect(await screen.findByText('No workspaces yet')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Go to Profiles' })).toHaveAttribute(
      'href',
      '/profiles',
    );
  });

  it('shows each workspace with its projects and an empty state with a direct action', async () => {
    const { services } = await seeded();
    renderPage(services);
    expect(
      await screen.findByRole('region', { name: 'Projects in Claude (work)' }),
    ).toBeInTheDocument();
    expect(screen.getByRole('region', { name: 'Projects in ChatGPT' })).toBeInTheDocument();
    expect(screen.getAllByText('No projects yet. Create the first one.')).toHaveLength(2);
  });

  it('creates projects; the first one of a workspace becomes active', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });

    await createViaUi('Claude (work)', 'Alpha');
    expect(await section('Claude (work)').findByText('Active project')).toBeInTheDocument();
    await createViaUi('Claude (work)', 'Beta');
    await waitFor(() => expect(section('Claude (work)').getAllByRole('listitem')).toHaveLength(2));
    expect(section('Claude (work)').getAllByText('Active project')).toHaveLength(1);
    expect(
      item('Beta').getByRole('button', { name: 'Set Beta as active project' }),
    ).toBeInTheDocument();
    expect(
      item('Alpha').queryByRole('button', { name: /Set Alpha as active/ }),
    ).not.toBeInTheDocument();
    expect(
      section('ChatGPT').getByText('No projects yet. Create the first one.'),
    ).toBeInTheDocument();
  });

  it('validates the form before calling the service', async () => {
    const { services } = await seeded();
    const spy = vi.spyOn(services, 'createProject');
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });

    await userEvent.click(screen.getByRole('button', { name: 'New project in Claude (work)' }));
    const dialog = screen.getByRole('dialog');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Create project' }));
    expect(within(dialog).getByText('Name must not be empty')).toBeInTheDocument();
    expect(within(dialog).getByLabelText('Project name')).toHaveAttribute('aria-invalid', 'true');

    await userEvent.type(within(dialog).getByLabelText('Project name'), 'Alpha');
    await userEvent.type(within(dialog).getByLabelText('Start date'), '2026-11-10');
    await userEvent.type(within(dialog).getByLabelText('Target date'), '2026-11-09');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Create project' }));
    expect(
      within(dialog).getByText('Target date must not be before the start date'),
    ).toBeInTheDocument();
    expect(spy).not.toHaveBeenCalled();
  });

  it('shows a duplicate-name conflict inside the dialog and keeps the input', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.click(screen.getByRole('button', { name: 'New project in Claude (work)' }));
    const dialog = screen.getByRole('dialog');
    await userEvent.type(within(dialog).getByLabelText('Project name'), 'alpha');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Create project' }));
    expect(await within(dialog).findByRole('alert')).toHaveTextContent(
      "A project named 'alpha' already exists",
    );
    expect(within(dialog).getByLabelText('Project name')).toHaveValue('alpha');
  });

  it('edits a project', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.click(await screen.findByRole('button', { name: 'Edit Alpha' }));
    const dialog = screen.getByRole('dialog', { name: 'Edit project' });
    expect(within(dialog).queryByLabelText('Workspace')).not.toBeInTheDocument();
    await userEvent.clear(within(dialog).getByLabelText('Project name'));
    await userEvent.type(within(dialog).getByLabelText('Project name'), 'Alpha 2');
    await userEvent.selectOptions(within(dialog).getByLabelText('Priority'), 'high');
    await userEvent.selectOptions(within(dialog).getByLabelText('Development phase'), 'bug_fixing');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Save' }));

    const row = await screen.findByRole('listitem', { name: 'Alpha 2' });
    expect(row).toHaveTextContent('High priority · Bug fixing');
  });

  it('switches the active project', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');
    await createViaUi('Claude (work)', 'Beta');

    await userEvent.click(
      await screen.findByRole('button', { name: 'Set Beta as active project' }),
    );
    expect(await screen.findByRole('status')).toHaveTextContent(
      'Beta is now the active project of Claude (work).',
    );
    await waitFor(() => expect(item('Beta').getByText('Active project')).toBeInTheDocument());
    expect(item('Alpha').queryByText('Active project')).not.toBeInTheDocument();
  });

  it('archives and restores through the status filter', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.click(await screen.findByRole('button', { name: 'Archive Alpha' }));
    await waitFor(() =>
      expect(screen.queryByRole('listitem', { name: 'Alpha' })).not.toBeInTheDocument(),
    );

    await userEvent.selectOptions(screen.getByLabelText('Status'), 'archived');
    const archived = await screen.findByRole('listitem', { name: 'Alpha' });
    expect(within(archived).getByText('Archived')).toBeInTheDocument();
    expect(within(archived).queryByRole('button', { name: 'Edit Alpha' })).not.toBeInTheDocument();

    await userEvent.click(within(archived).getByRole('button', { name: 'Restore Alpha' }));
    await waitFor(() =>
      expect(screen.queryByRole('listitem', { name: 'Alpha' })).not.toBeInTheDocument(),
    );
    await userEvent.selectOptions(screen.getByLabelText('Status'), 'open');
    const restored = await screen.findByRole('listitem', { name: 'Alpha' });
    expect(within(restored).queryByText('Active project')).not.toBeInTheDocument();
  });

  it('asks for confirmation before deleting', async () => {
    const { services } = await seeded();
    const spy = vi.spyOn(services, 'deleteProject');
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.click(await screen.findByRole('button', { name: 'Delete Alpha' }));
    const dialog = screen.getByRole('dialog', { name: 'Delete project?' });
    expect(dialog).toHaveTextContent('history stays in the database');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(spy).not.toHaveBeenCalled();
    expect(screen.getByRole('listitem', { name: 'Alpha' })).toBeInTheDocument();

    await userEvent.click(screen.getByRole('button', { name: 'Delete Alpha' }));
    await userEvent.click(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Delete project' }),
    );
    await waitFor(() =>
      expect(screen.queryByRole('listitem', { name: 'Alpha' })).not.toBeInTheDocument(),
    );
    expect(spy).toHaveBeenCalledOnce();
    expect(screen.getByRole('status')).toHaveTextContent('Deleted Alpha.');
  });

  it('changes a project status from the row', async () => {
    const { services } = await seeded();
    renderPage(services);
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.selectOptions(await screen.findByLabelText('Status of Alpha'), 'paused');
    await waitFor(() =>
      expect(item('Alpha').getByText('Paused', { selector: 'span' })).toBeInTheDocument(),
    );
  });

  it('explains why an action was refused, for example during a running session', async () => {
    const { services } = await seeded();
    const refuse = () =>
      Promise.reject(new ServiceError('conflict', 'project has a running session'));
    renderPage({ ...services, setProjectStatus: refuse });
    await screen.findByRole('region', { name: 'Projects in Claude (work)' });
    await createViaUi('Claude (work)', 'Alpha');

    await userEvent.click(await screen.findByRole('button', { name: 'Archive Alpha' }));
    expect(await screen.findByRole('alert')).toHaveTextContent('project has a running session');
    expect(screen.getByRole('listitem', { name: 'Alpha' })).toBeInTheDocument();
  });

  it('filters by search text and by workspace', async () => {
    const { services, claude, chatgpt } = await seeded();
    await services.createProject({
      workspaceId: claude.id,
      name: 'Folya API',
      description: 'Billing service',
    });
    await services.createProject({ workspaceId: chatgpt.id, name: 'ProjectDock' });
    renderPage(services);
    await screen.findByRole('listitem', { name: 'ProjectDock' });

    await userEvent.type(screen.getByLabelText('Search projects'), 'billing');
    await waitFor(() =>
      expect(screen.queryByRole('listitem', { name: 'ProjectDock' })).not.toBeInTheDocument(),
    );
    expect(screen.getByRole('listitem', { name: 'Folya API' })).toBeInTheDocument();

    await userEvent.clear(screen.getByLabelText('Search projects'));
    await userEvent.selectOptions(screen.getByLabelText('Workspace'), chatgpt.id);
    await waitFor(() =>
      expect(
        screen.queryByRole('region', { name: 'Projects in Claude (work)' }),
      ).not.toBeInTheDocument(),
    );
    expect(await screen.findByRole('listitem', { name: 'ProjectDock' })).toBeInTheDocument();

    await userEvent.type(screen.getByLabelText('Search projects'), 'zzz');
    expect(await screen.findByText('No projects match your filters.')).toBeInTheDocument();
  });

  it('shows a retryable error when loading fails', async () => {
    let fail = true;
    const base = fakeServices();
    renderPage({
      ...base,
      listProjects: (f) =>
        fail ? Promise.reject(new ServiceError('database', 'locked')) : base.listProjects(f),
    });
    expect(await screen.findByRole('alert')).toHaveTextContent('locked');
    fail = false;
    await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByText('No workspaces yet')).toBeInTheDocument();
  });
});
