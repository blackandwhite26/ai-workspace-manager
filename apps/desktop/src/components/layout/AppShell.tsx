import { Suspense, useEffect, useRef } from 'react';
import { Outlet } from 'react-router';
import { useUiStore } from '../../stores/ui';
import { LoadingState } from '../feedback/LoadingState';
import { Header } from './Header';
import { Sidebar } from './Sidebar';

export function AppShell() {
  const theme = useUiStore((s) => s.theme);
  const mainRef = useRef<HTMLElement>(null);

  useEffect(() => {
    document.documentElement.dataset.theme = theme;
  }, [theme]);

  return (
    <div className="flex h-full bg-bg text-fg">
      {/* A button, not an anchor: the hash router owns location.hash */}
      <button
        type="button"
        className="sr-only focus:not-sr-only focus:absolute focus:left-2 focus:top-2 focus:z-10 focus:rounded-md focus:bg-accent focus:px-3 focus:py-1.5 focus:text-accent-fg"
        onClick={() => mainRef.current?.focus()}
      >
        Skip to content
      </button>
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col">
        <Header />
        <main
          ref={mainRef}
          id="main"
          tabIndex={-1}
          className="flex-1 overflow-auto p-6 outline-none"
        >
          <Suspense fallback={<LoadingState />}>
            <Outlet />
          </Suspense>
        </main>
      </div>
    </div>
  );
}
