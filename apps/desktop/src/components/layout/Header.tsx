import { Moon, PanelLeftClose, PanelLeftOpen, Sun } from 'lucide-react';
import { useMatches } from 'react-router';
import { useUiStore } from '../../stores/ui';

const iconButton =
  'inline-flex size-8 items-center justify-center rounded-md text-muted hover:bg-surface-2 hover:text-fg';

function useTitle(): string {
  const matches = useMatches();
  for (const m of [...matches].reverse()) {
    const title = (m.handle as { title?: string } | undefined)?.title;
    if (title) return title;
  }
  return 'AI Workspace Manager';
}

export function Header() {
  const title = useTitle();
  const collapsed = useUiStore((s) => s.sidebarCollapsed);
  const theme = useUiStore((s) => s.theme);
  const toggleSidebar = useUiStore((s) => s.toggleSidebar);
  const toggleTheme = useUiStore((s) => s.toggleTheme);
  const nextTheme = theme === 'dark' ? 'light' : 'dark';

  return (
    <header className="flex h-12 shrink-0 items-center gap-2 border-b border-line bg-surface px-3">
      <button
        type="button"
        className={iconButton}
        aria-label={collapsed ? 'Expand sidebar' : 'Collapse sidebar'}
        aria-expanded={!collapsed}
        aria-controls="sidebar"
        onClick={toggleSidebar}
      >
        {collapsed ? (
          <PanelLeftOpen aria-hidden="true" className="size-4" />
        ) : (
          <PanelLeftClose aria-hidden="true" className="size-4" />
        )}
      </button>
      <h1 className="flex-1 truncate text-sm font-semibold">{title}</h1>
      <button
        type="button"
        className={iconButton}
        aria-label={`Switch to ${nextTheme} theme`}
        onClick={toggleTheme}
      >
        {theme === 'dark' ? (
          <Sun aria-hidden="true" className="size-4" />
        ) : (
          <Moon aria-hidden="true" className="size-4" />
        )}
      </button>
    </header>
  );
}
