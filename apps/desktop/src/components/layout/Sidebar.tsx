import { NavLink } from 'react-router';
import { NAV_GROUPS } from '../../app/nav';
import { AppStatus } from '../../features/appStatus/AppStatus';
import { useUiStore } from '../../stores/ui';

export function Sidebar() {
  const collapsed = useUiStore((s) => s.sidebarCollapsed);
  return (
    <aside
      id="sidebar"
      data-collapsed={collapsed}
      className={`flex shrink-0 flex-col border-r border-line bg-surface transition-[width] duration-150 ${
        collapsed ? 'w-14' : 'w-56'
      }`}
    >
      <div className="flex h-12 items-center px-4 font-semibold">
        <span aria-hidden="true" className="size-2 rounded-full bg-accent" />
        <span className={collapsed ? 'sr-only' : 'ml-3 truncate'}>AI Workspace Manager</span>
      </div>
      <nav aria-label="Primary" className="flex-1 overflow-y-auto px-2 pb-4">
        {NAV_GROUPS.map((group) => (
          <div key={group.label} className="mt-4">
            <h2
              aria-hidden={collapsed}
              className={
                collapsed
                  ? 'sr-only'
                  : 'px-2 pb-1 text-[11px] font-medium uppercase tracking-wide text-muted'
              }
            >
              {group.label}
            </h2>
            <ul className="space-y-0.5">
              {group.items.map((item) => (
                <li key={item.path}>
                  <NavLink
                    to={item.path}
                    title={collapsed ? item.label : undefined}
                    className={({ isActive }) =>
                      `flex h-8 items-center gap-3 rounded-md px-2 ${
                        isActive
                          ? 'bg-surface-2 text-fg'
                          : 'text-muted hover:bg-surface-2 hover:text-fg'
                      }`
                    }
                  >
                    <item.icon aria-hidden="true" className="size-4 shrink-0" />
                    <span className={collapsed ? 'sr-only' : 'truncate'}>{item.label}</span>
                  </NavLink>
                </li>
              ))}
            </ul>
          </div>
        ))}
      </nav>
      {collapsed ? null : (
        <div className="border-t border-line px-4 py-3">
          <AppStatus />
        </div>
      )}
    </aside>
  );
}
