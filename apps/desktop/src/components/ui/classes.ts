/** Shared class strings until the full component set (US-0004) replaces them. */
export const buttonClass =
  'inline-flex items-center justify-center gap-2 rounded-md border border-line bg-surface-2 px-3 py-1.5 text-fg hover:border-accent disabled:cursor-not-allowed disabled:opacity-50 disabled:hover:border-line';

export const primaryButtonClass =
  'inline-flex items-center justify-center gap-2 rounded-md bg-accent px-3 py-1.5 font-medium text-accent-fg hover:opacity-90 disabled:cursor-not-allowed disabled:opacity-50';

/** Field styling without a width, for compact controls such as a select inside a row of buttons. */
export const controlClass =
  'rounded-md border border-line bg-bg px-2.5 py-1.5 text-fg placeholder:text-muted';

export const inputClass = `w-full ${controlClass}`;
