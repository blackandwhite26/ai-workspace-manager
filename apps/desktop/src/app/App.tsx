import { useMemo } from 'react';
import { RouterProvider, createHashRouter } from 'react-router';
import { createAppRoutes } from './router';

export function App() {
  // Hash routing keeps deep links working under the Tauri asset protocol.
  const router = useMemo(() => createHashRouter(createAppRoutes()), []);
  return <RouterProvider router={router} />;
}
