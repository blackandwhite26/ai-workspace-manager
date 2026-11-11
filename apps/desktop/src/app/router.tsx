import { Navigate, type RouteObject } from 'react-router';
import { NotFound, RouteError } from '../components/feedback/RouteError';
import { AppShell } from '../components/layout/AppShell';
import { ProfilesPage } from '../features/profiles/ProfilesPage';
import { ProjectDetailPage } from '../features/projects/ProjectDetailPage';
import { ProjectsPage } from '../features/projects/ProjectsPage';
import { WorkspaceDetailPage } from '../features/workspaces/WorkspaceDetailPage';
import { PlaceholderPage } from '../features/placeholder/PlaceholderPage';
import { ALL_NAV_ITEMS } from './nav';

function pageFor(item: (typeof ALL_NAV_ITEMS)[number]) {
  switch (item.path) {
    case '/profiles':
      return <ProfilesPage />;
    case '/projects':
      return <ProjectsPage />;
    default:
      return <PlaceholderPage item={item} />;
  }
}

/** Route table. Errors render inside the shell so navigation stays usable. */
export function createAppRoutes(): RouteObject[] {
  return [
    {
      path: '/',
      element: <AppShell />,
      children: [
        {
          errorElement: <RouteError />,
          children: [
            { index: true, element: <Navigate to="/overview" replace /> },
            ...ALL_NAV_ITEMS.map((item): RouteObject => ({
              path: item.path.slice(1),
              element: pageFor(item),
              handle: { title: item.label },
            })),
            {
              path: 'projects/:projectId',
              element: <ProjectDetailPage />,
              handle: { title: 'Project' },
            },
            {
              path: 'workspaces/:workspaceId',
              element: <WorkspaceDetailPage />,
              handle: { title: 'Workspace' },
            },
            { path: '*', element: <NotFound />, handle: { title: 'Not found' } },
          ],
        },
      ],
    },
  ];
}
