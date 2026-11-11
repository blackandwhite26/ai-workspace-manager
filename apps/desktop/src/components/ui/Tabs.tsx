import { useId, type KeyboardEvent, type ReactNode } from 'react';

export interface TabItem<Id extends string> {
  id: Id;
  label: string;
}

interface TabsProps<Id extends string> {
  label: string;
  tabs: readonly TabItem<Id>[];
  active: Id;
  onChange: (id: Id) => void;
  children: ReactNode;
}

/** Accessible tabs: roving tabindex, arrow keys, Home and End. The panel is the children. */
export function Tabs<Id extends string>({
  label,
  tabs,
  active,
  onChange,
  children,
}: TabsProps<Id>) {
  const base = useId();
  const tabId = (id: string) => `${base}-tab-${id}`;
  const panelId = `${base}-panel`;

  function targetIndex(key: string, index: number): number | null {
    switch (key) {
      case 'ArrowRight':
        return (index + 1) % tabs.length;
      case 'ArrowLeft':
        return (index - 1 + tabs.length) % tabs.length;
      case 'Home':
        return 0;
      case 'End':
        return tabs.length - 1;
      default:
        return null;
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLDivElement>) {
    const next = targetIndex(
      event.key,
      tabs.findIndex((t) => t.id === active),
    );
    if (next === null) return;
    event.preventDefault();
    const target = tabs[next];
    if (target) {
      onChange(target.id);
      document.getElementById(tabId(target.id))?.focus();
    }
  }

  return (
    <div>
      <div
        role="tablist"
        aria-label={label}
        onKeyDown={onKeyDown}
        className="flex gap-1 border-b border-line"
      >
        {tabs.map((t) => (
          <button
            key={t.id}
            id={tabId(t.id)}
            type="button"
            role="tab"
            aria-selected={t.id === active}
            aria-controls={panelId}
            tabIndex={t.id === active ? 0 : -1}
            onClick={() => onChange(t.id)}
            className={`-mb-px border-b-2 px-3 py-2 ${
              t.id === active
                ? 'border-accent text-fg'
                : 'border-transparent text-muted hover:text-fg'
            }`}
          >
            {t.label}
          </button>
        ))}
      </div>
      <div id={panelId} role="tabpanel" aria-labelledby={tabId(active)} className="pt-4">
        {children}
      </div>
    </div>
  );
}
