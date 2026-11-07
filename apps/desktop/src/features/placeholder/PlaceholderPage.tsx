import type { NavItem } from '../../app/nav';

/** Temporary page until the owning story ships. Keeps navigation testable. */
export function PlaceholderPage({ item }: { item: NavItem }) {
  return (
    <section aria-labelledby="page-title-placeholder" className="max-w-2xl">
      <h2 id="page-title-placeholder" className="text-lg font-semibold">
        {item.label}
      </h2>
      <p className="mt-2 text-muted">{item.description}</p>
      <p className="mt-4 text-muted">
        Not built yet. Planned in <span className="text-fg">{item.story}</span>.
      </p>
    </section>
  );
}
