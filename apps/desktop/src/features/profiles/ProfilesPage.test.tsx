import { render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { MemoryRouter } from 'react-router';
import { describe, expect, it, vi } from 'vitest';
import { ServicesProvider } from '../../services/ServicesProvider';
import { fakeServices } from '../../services/testing';
import { ServiceError, type ChromeStatus, type Services } from '../../services/types';
import { ProfilesPage } from './ProfilesPage';

function renderPage(services: Services = fakeServices()) {
  render(
    <MemoryRouter>
      <ServicesProvider services={services}>
        <ProfilesPage />
      </ServicesProvider>
    </MemoryRouter>,
  );
  return services;
}

const row = (name: RegExp) => screen.getByRole('row', { name });
const rowFor = async (dir: string) =>
  within(await screen.findByRole('row', { name: new RegExp(`\\(${dir}\\)`) }));

async function ready() {
  await screen.findByRole('table');
}

describe('Profiles page', () => {
  it('lists discovered profiles, marking duplicates and unregistered ones', async () => {
    renderPage();
    await ready();
    expect(screen.getByText('3 profiles, 0 registered')).toBeInTheDocument();
    const rows = screen.getAllByRole('row').slice(1);
    expect(rows).toHaveLength(3);
    expect(within(row(/Personal \(Default\)/)).getByText('Not registered')).toBeInTheDocument();
    expect(screen.getAllByText(/same name as another profile/)).toHaveLength(2);
  });

  it('registers a profile as a workspace', async () => {
    const services = fakeServices();
    const spy = vi.spyOn(services, 'registerWorkspace');
    renderPage(services);
    await ready();

    await userEvent.click(screen.getByRole('button', { name: /Register Personal \(Default\)/ }));
    const dialog = screen.getByRole('dialog', { name: 'Register workspace' });
    expect(within(dialog).getByLabelText('Workspace name')).toHaveValue('Personal');

    await userEvent.clear(within(dialog).getByLabelText('Workspace name'));
    await userEvent.type(within(dialog).getByLabelText('Workspace name'), 'Claude (personal)');
    await userEvent.selectOptions(within(dialog).getByLabelText('AI provider'), 'claude');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Register' }));

    await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
    expect(spy).toHaveBeenCalledWith(
      expect.objectContaining({
        name: 'Claude (personal)',
        providerId: 'claude',
        chromeProfileDirectory: 'Default',
      }),
    );
    const updated = await rowFor('Default');
    expect(updated.getByText('Claude (personal)')).toBeInTheDocument();
    expect(updated.getByText('Claude')).toBeInTheDocument();
    expect(updated.getByText('Registered')).toBeInTheDocument();
    expect(screen.getByText('3 profiles, 1 registered')).toBeInTheDocument();
  });

  it('validates the form before calling the service', async () => {
    const services = fakeServices();
    const spy = vi.spyOn(services, 'registerWorkspace');
    renderPage(services);
    await ready();

    await userEvent.click(screen.getByRole('button', { name: /Register Personal/ }));
    const dialog = screen.getByRole('dialog');
    await userEvent.clear(within(dialog).getByLabelText('Workspace name'));
    await userEvent.click(within(dialog).getByRole('button', { name: 'Register' }));

    expect(within(dialog).getByText('Name must not be empty')).toBeInTheDocument();
    expect(within(dialog).getByText('Choose a provider')).toBeInTheDocument();
    expect(within(dialog).getByLabelText('Workspace name')).toHaveAttribute('aria-invalid', 'true');
    expect(spy).not.toHaveBeenCalled();
  });

  it('shows a service error inside the dialog and keeps the input', async () => {
    const services = fakeServices({
      registerWorkspace: () =>
        Promise.reject(
          new ServiceError('conflict', "Chrome profile 'Default' is already assigned to 'Other'"),
        ),
    });
    renderPage(services);
    await ready();

    await userEvent.click(screen.getByRole('button', { name: /Register Personal/ }));
    const dialog = screen.getByRole('dialog');
    await userEvent.selectOptions(within(dialog).getByLabelText('AI provider'), 'gemini');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Register' }));

    expect(await within(dialog).findByRole('alert')).toHaveTextContent('already assigned to');
    expect(within(dialog).getByLabelText('Workspace name')).toHaveValue('Personal');
  });

  it('edits an existing workspace', async () => {
    const services = fakeServices();
    await services.registerWorkspace({
      name: 'Old name',
      providerId: 'claude',
      chromeProfileDirectory: 'Profile 1',
    });
    renderPage(services);
    await ready();

    await userEvent.click(screen.getByRole('button', { name: /Edit Old name \(Profile 1\)/ }));
    const dialog = screen.getByRole('dialog', { name: 'Edit workspace' });
    expect(within(dialog).getByLabelText('AI provider')).toHaveValue('claude');
    await userEvent.clear(within(dialog).getByLabelText('Workspace name'));
    await userEvent.type(within(dialog).getByLabelText('Workspace name'), 'New name');
    await userEvent.selectOptions(within(dialog).getByLabelText('AI provider'), 'chatgpt');
    await userEvent.click(within(dialog).getByRole('button', { name: 'Save' }));

    const updated = await rowFor('Profile 1');
    await waitFor(() => expect(updated.getByText('New name')).toBeInTheDocument());
    expect(updated.getByText('ChatGPT')).toBeInTheDocument();
  });

  it('closes the dialog with Escape and returns focus to the button that opened it', async () => {
    renderPage();
    await ready();
    const button = screen.getByRole('button', { name: /Register Personal/ });
    await userEvent.click(button);
    expect(screen.getByRole('dialog')).toBeInTheDocument();
    await userEvent.keyboard('{Escape}');
    expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
    expect(button).toHaveFocus();
  });

  it('opens Chrome for a profile and reports the result', async () => {
    const services = fakeServices();
    const spy = vi.spyOn(services, 'launchChromeProfile');
    renderPage(services);
    await ready();

    await userEvent.click(
      screen.getByRole('button', { name: /Open Chrome for Personal \(Default\)/ }),
    );
    expect(spy).toHaveBeenCalledWith('Default');
    expect(await screen.findByRole('status')).toHaveTextContent('Opened Personal (Default).');
  });

  it('shows why Chrome could not be opened', async () => {
    renderPage(
      fakeServices({
        launchChromeProfile: () =>
          Promise.reject(
            new ServiceError('chrome_launch_failed', 'could not start Chrome: permission denied'),
          ),
      }),
    );
    await ready();
    await userEvent.click(screen.getByRole('button', { name: /Open Chrome for Personal/ }));
    expect(await screen.findByRole('alert')).toHaveTextContent('permission denied');
  });

  it('disables Open Chrome and explains when Chrome is not installed', async () => {
    const base = await fakeServices().getChromeStatus();
    const status: ChromeStatus = {
      ...base,
      executable: null,
      executableProblem: {
        code: 'chrome_not_installed',
        message: 'Google Chrome was not found. Searched: C:\\x\\chrome.exe',
      },
    };
    renderPage(fakeServices({ getChromeStatus: () => Promise.resolve(status) }));
    await ready();
    expect(screen.getByRole('alert')).toHaveTextContent('Google Chrome was not found');
    for (const b of screen.getAllByRole('button', { name: /Open Chrome for/ }))
      expect(b).toBeDisabled();
    // registering still works without Chrome
    expect(screen.getByRole('button', { name: /Register Personal/ })).toBeEnabled();
  });

  it('saves a custom Chrome location and refreshes', async () => {
    const services = fakeServices();
    const setSpy = vi.spyOn(services, 'setChromePaths');
    const statusSpy = vi.spyOn(services, 'getChromeStatus');
    renderPage(services);
    await ready();
    const calls = statusSpy.mock.calls.length;

    await userEvent.click(screen.getByText('Chrome location'));
    await userEvent.type(
      await screen.findByLabelText('Chrome executable'),
      'D:\\Portable\\chrome.exe',
    );
    await userEvent.click(screen.getByRole('button', { name: 'Save location' }));

    expect(setSpy).toHaveBeenCalledWith({
      executable: 'D:\\Portable\\chrome.exe',
      userDataDir: null,
    });
    expect(await screen.findByText('Chrome location saved.')).toBeInTheDocument();
    await waitFor(() => expect(statusSpy.mock.calls.length).toBeGreaterThan(calls));
  });

  it('lists registered workspaces whose Chrome profile no longer exists', async () => {
    const base = await fakeServices().getChromeStatus();
    renderPage(
      fakeServices({
        getChromeStatus: () =>
          Promise.resolve({
            ...base,
            missingProfiles: [
              { workspaceId: 'w9', workspaceName: 'Vanished', chromeProfileDirectory: 'Profile 7' },
            ],
          }),
      }),
    );
    const region = await screen.findByRole('region', { name: 'Missing profiles' });
    expect(region).toHaveTextContent('Vanished');
    expect(region).toHaveTextContent('Profile 7');
  });

  it('filters by search text and by provider', async () => {
    const services = fakeServices();
    await services.registerWorkspace({
      name: 'Claude one',
      providerId: 'claude',
      chromeProfileDirectory: 'Profile 1',
    });
    await services.registerWorkspace({
      name: 'Gemini two',
      providerId: 'gemini',
      chromeProfileDirectory: 'Profile 2',
    });
    renderPage(services);
    await ready();

    await userEvent.type(screen.getByLabelText('Search profiles'), 'gemini');
    expect(screen.getAllByRole('row').slice(1)).toHaveLength(1);
    expect(screen.getByText('Gemini two')).toBeInTheDocument();

    await userEvent.clear(screen.getByLabelText('Search profiles'));
    await userEvent.selectOptions(screen.getByLabelText('Provider'), 'claude');
    expect(screen.getAllByRole('row').slice(1)).toHaveLength(1);
    expect(screen.getByText('Claude one')).toBeInTheDocument();

    await userEvent.type(screen.getByLabelText('Search profiles'), 'zzz');
    expect(screen.getByText('No profiles match your filters.')).toBeInTheDocument();
  });

  it('shows an empty state with a direct action when no profiles are found', async () => {
    const base = await fakeServices().getChromeStatus();
    const services = fakeServices({
      getChromeStatus: () => Promise.resolve({ ...base, profiles: [] }),
    });
    const spy = vi.spyOn(services, 'getChromeStatus');
    renderPage(services);
    expect(await screen.findByText('No Chrome profiles found')).toBeInTheDocument();
    const before = spy.mock.calls.length;
    await userEvent.click(
      within(screen.getByText('No Chrome profiles found').parentElement!).getByRole('button', {
        name: 'Refresh',
      }),
    );
    await waitFor(() => expect(spy.mock.calls.length).toBeGreaterThan(before));
  });

  it('shows a retryable error when loading fails', async () => {
    let fail = true;
    const services = fakeServices({
      getChromeStatus: () =>
        fail
          ? Promise.reject(new ServiceError('database', 'locked'))
          : fakeServices().getChromeStatus(),
    });
    renderPage(services);
    expect(await screen.findByRole('alert')).toHaveTextContent('locked');
    fail = false;
    await userEvent.click(screen.getByRole('button', { name: 'Try again' }));
    expect(await screen.findByRole('table')).toBeInTheDocument();
  });
});
