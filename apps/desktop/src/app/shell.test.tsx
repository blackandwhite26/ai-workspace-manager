import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { lazy } from 'react';
import { RouterProvider, createMemoryRouter } from 'react-router';
import { beforeEach, describe, expect, it } from 'vitest';
import { useUiStore } from '../stores/ui';
import { ALL_NAV_ITEMS } from './nav';
import { createAppRoutes } from './router';

function renderAt(path: string, routes = createAppRoutes()) {
  const router = createMemoryRouter(routes, { initialEntries: [path] });
  render(<RouterProvider router={router} />);
  return router;
}

beforeEach(() => {
  useUiStore.setState({ sidebarCollapsed: false, theme: 'dark' });
});

describe('navigation', () => {
  it('lists every page in the three groups from the PRD', () => {
    renderAt('/overview');
    const nav = screen.getByRole('navigation', { name: 'Primary' });
    for (const item of ALL_NAV_ITEMS) {
      expect(within(nav).getByRole('link', { name: item.label })).toBeInTheDocument();
    }
    expect(within(nav).getAllByRole('link')).toHaveLength(9);
    for (const group of ['Workspace', 'Manage', 'System']) {
      expect(within(nav).getByRole('heading', { name: group })).toBeInTheDocument();
    }
  });

  it('redirects the root to Overview', () => {
    const router = renderAt('/');
    expect(router.state.location.pathname).toBe('/overview');
    expect(screen.getByRole('heading', { level: 1, name: 'Overview' })).toBeInTheDocument();
  });

  it('updates the header and marks the active link when navigating', async () => {
    renderAt('/overview');
    await userEvent.click(screen.getByRole('link', { name: 'Projects' }));
    expect(screen.getByRole('heading', { level: 1, name: 'Projects' })).toBeInTheDocument();
    expect(screen.getByRole('link', { name: 'Projects' })).toHaveAttribute('aria-current', 'page');
    expect(screen.getByRole('link', { name: 'Overview' })).not.toHaveAttribute('aria-current');
  });

  it('shows a not-found state inside the shell for unknown routes', () => {
    renderAt('/nope');
    expect(screen.getByRole('alert')).toHaveTextContent('Page not found');
    expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  });
});

describe('sidebar', () => {
  it('collapses and expands while keeping accessible link names', async () => {
    renderAt('/overview');
    const toggle = screen.getByRole('button', { name: 'Collapse sidebar' });
    expect(toggle).toHaveAttribute('aria-expanded', 'true');

    await userEvent.click(toggle);
    const expand = screen.getByRole('button', { name: 'Expand sidebar' });
    expect(expand).toHaveAttribute('aria-expanded', 'false');
    expect(document.getElementById('sidebar')).toHaveAttribute('data-collapsed', 'true');
    expect(screen.getByRole('link', { name: 'Sessions' })).toBeInTheDocument();

    await userEvent.click(expand);
    expect(document.getElementById('sidebar')).toHaveAttribute('data-collapsed', 'false');
  });
});

describe('theme', () => {
  it('defaults to dark and can switch to light and back', async () => {
    renderAt('/overview');
    expect(document.documentElement.dataset.theme).toBe('dark');

    await userEvent.click(screen.getByRole('button', { name: 'Switch to light theme' }));
    expect(document.documentElement.dataset.theme).toBe('light');

    await userEvent.click(screen.getByRole('button', { name: 'Switch to dark theme' }));
    expect(document.documentElement.dataset.theme).toBe('dark');
  });
});

describe('loading and error states', () => {
  it('shows an accessible loading state inside the shell while a page suspends', () => {
    const Never = lazy(() => new Promise<never>(() => {}));
    const routes = createAppRoutes();
    const children = routes[0]?.children?.[0]?.children;
    if (!children) throw new Error('unexpected route shape');
    children.unshift({ path: 'slow', element: <Never />, handle: { title: 'Slow' } });

    renderAt('/slow', routes);
    expect(screen.getByRole('status')).toHaveTextContent('Loading');
    expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  });

  it('contains a page crash inside the shell and offers a way out', () => {
    function Boom(): never {
      throw new Error('kaboom');
    }
    const routes = createAppRoutes();
    const children = routes[0]?.children?.[0]?.children;
    if (!children) throw new Error('unexpected route shape');
    children.unshift({ path: 'boom', element: <Boom />, handle: { title: 'Boom' } });

    // React logs caught render errors; keep test output readable.
    const originalError = console.error;
    console.error = () => {};
    try {
      renderAt('/boom', routes);
    } finally {
      console.error = originalError;
    }

    const alert = screen.getByRole('alert');
    expect(alert).toHaveTextContent('Something went wrong');
    expect(alert).toHaveTextContent('kaboom');
    expect(screen.getByRole('link', { name: 'Go to Overview' })).toBeInTheDocument();
    expect(screen.getByRole('navigation', { name: 'Primary' })).toBeInTheDocument();
  });
});
