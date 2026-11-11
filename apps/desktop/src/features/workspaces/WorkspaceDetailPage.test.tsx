import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter, Route, Routes } from 'react-router';
import { describe, expect, it, vi } from 'vitest';
import { ServicesProvider } from '../../services/ServicesProvider';
import { fakeServices } from '../../services/testing';
import { ServiceError, type Services } from '../../services/types';
import { WorkspaceDetailPage } from './WorkspaceDetailPage';

function renderAt(services: Services, workspaceId: string) {
  render(
    <MemoryRouter initialEntries={[`/workspaces/${workspaceId}`]}>
      <ServicesProvider services={services}>
        <Routes>
          <Route path="/workspaces/:workspaceId" element={<WorkspaceDetailPage />} />
          <Route path="/profiles" element={<p>Profiles page</p>} />
          <Route path="/projects" element={<p>Projects page</p>} />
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
    chromeProfileDirectory: 'Profile 1',
    accountLabel: 'main',
  });
  const alpha = await services.createProject({ workspaceId: ws.id, name: 'Alpha' });
  const beta = await services.createProject({ workspaceId: ws.id, name: 'Beta' });
  return { services, ws, alpha, beta };
}

describe('Workspace detail page', () => {
  it('shows the workspace, its provider, profile and projects', async () => {
    const { services, ws, alpha } = await seeded();
    renderAt(services, ws.id);
    expect(await screen.findByRole('heading', { name: /Claude \(work\)/ })).toBeInTheDocument();
    expect(screen.getByText('Enabled')).toBeInTheDocument();
    expect(screen.getByText(/Claude · main · Chrome profile Profile 1/)).toBeInTheDocument();
    expect(screen.getByText('2 in total')).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Alpha' })).toHaveAttribute(
      'href',
      `/projects/${alpha.id}`,
    );
    expect(
      within(screen.getByRole('listitem', { name: 'Alpha' })).getByText('Active project'),
    ).toBeInTheDocument();
  });

  it('switches the active project', async () => {
    const { services } = await seeded();
    const ws = (await services.listWorkspaces())[0]!;
    renderAt(services, ws.id);
    await userEvent.click(
      await screen.findByRole('button', { name: 'Set Beta as active project' }),
    );
    expect(await screen.findByRole('status')).toHaveTextContent('Beta is now the active project.');
    await waitFor(() =>
      expect(
        within(screen.getByRole('listitem', { name: 'Beta' })).getByText('Active project'),
      ).toBeInTheDocument(),
    );
  });

  it('disables and enables the workspace', async () => {
    const { services, ws } = await seeded();
    renderAt(services, ws.id);
    await userEvent.click(await screen.findByRole('button', { name: 'Disable workspace' }));
    expect(await screen.findByText('Disabled')).toBeInTheDocument();
    expect(screen.getByRole('status')).toHaveTextContent('Claude (work) is disabled.');
    await userEvent.click(screen.getByRole('button', { name: 'Enable workspace' }));
    expect(await screen.findByText('Enabled')).toBeInTheDocument();
  });

  it('edits the workspace name and provider', async () => {
    const { services, ws } = await seeded();
    renderAt(services, ws.id);
    await userEvent.click(await screen.findByRole('button', { name: 'Edit workspace' }));
    const dialog = screen.getByRole('dialog', { name: 'Edit workspace' });
    await userEvent.clear(within(dialog).getByLabelText('Workspace name'));
    await userEvent.type(within(dialog).getByLabelText('Workspace name'), 'Gemini home');
    await userEvent.selectOptions(within(dialog).getByLabelText('AI provider'), 'gemini');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Save' }));
    expect(await screen.findByRole('heading', { name: /Gemini home/ })).toBeInTheDocument();
    expect(screen.getByText(/Gemini · main/)).toBeInTheDocument();
  });

  it('archives only after confirmation, then returns to the profiles', async () => {
    const { services, ws } = await seeded();
    const spy = vi.spyOn(services, 'archiveWorkspace');
    renderAt(services, ws.id);
    await userEvent.click(await screen.findByRole('button', { name: 'Archive workspace' }));
    const dialog = screen.getByRole('dialog', { name: 'Archive workspace?' });
    expect(dialog).toHaveTextContent('history stay in the database');
    expect(dialog).toHaveTextContent('Profile 1');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Cancel' }));
    expect(spy).not.toHaveBeenCalled();

    await userEvent.click(screen.getByRole('button', { name: 'Archive workspace' }));
    await userEvent.click(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Archive workspace' }),
    );
    expect(await screen.findByText('Profiles page')).toBeInTheDocument();
    expect(spy).toHaveBeenCalledWith(ws.id);
  });

  it('refuses to archive during a running session and says why', async () => {
    const { services, ws } = await seeded();
    const base = await services.getWorkspaceDetail(ws.id);
    renderAt(
      {
        ...services,
        getWorkspaceDetail: () => Promise.resolve({ ...base, hasRunningSession: true }),
      },
      ws.id,
    );
    expect(await screen.findByRole('button', { name: 'Archive workspace' })).toBeDisabled();
    expect(screen.getByText(/Stop it before archiving/)).toBeInTheDocument();
  });

  it('shows the reason when the core refuses to archive', async () => {
    const { services, ws } = await seeded();
    renderAt(
      {
        ...services,
        archiveWorkspace: () =>
          Promise.reject(
            new ServiceError(
              'conflict',
              'Stop the running session before archiving this workspace.',
            ),
          ),
      },
      ws.id,
    );
    await userEvent.click(await screen.findByRole('button', { name: 'Archive workspace' }));
    await userEvent.click(
      within(screen.getByRole('dialog')).getByRole('button', { name: 'Archive workspace' }),
    );
    expect(await screen.findByRole('alert')).toHaveTextContent('Stop the running session');
    expect(screen.getByRole('heading', { name: /Claude \(work\)/ })).toBeInTheDocument();
  });

  it('offers a way back when the workspace does not exist', async () => {
    renderAt(fakeServices(), 'nope');
    expect(await screen.findByRole('alert')).toHaveTextContent('workspace nope');
    expect(screen.getByRole('link', { name: 'Back to profiles' })).toHaveAttribute(
      'href',
      '/profiles',
    );
  });
});
