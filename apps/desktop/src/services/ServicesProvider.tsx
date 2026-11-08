import { createContext, useContext, type ReactNode } from 'react';
import { createBrowserServices } from './browser';
import type { Services } from './types';

const ServicesContext = createContext<Services>(createBrowserServices());

export function ServicesProvider({
  services,
  children,
}: {
  services: Services;
  children: ReactNode;
}) {
  return <ServicesContext.Provider value={services}>{children}</ServicesContext.Provider>;
}

export function useServices(): Services {
  return useContext(ServicesContext);
}
