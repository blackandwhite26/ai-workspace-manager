import { useMemo } from 'react';
import { RouterProvider, createHashRouter } from 'react-router';
import { ServicesProvider } from '../services/ServicesProvider';
import { createServices } from '../services';
import { createAppRoutes } from './router';

export function App() {
  // Hash routing keeps deep links working under the Tauri asset protocol.
  const router = useMemo(() => createHashRouter(createAppRoutes()), []);
  const services = useMemo(() => createServices(), []);
  return (
    <ServicesProvider services={services}>
      <RouterProvider router={router} />
    </ServicesProvider>
  );
}
