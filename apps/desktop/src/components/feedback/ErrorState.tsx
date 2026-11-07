import type { ReactNode } from 'react';

interface ErrorStateProps {
  title: string;
  message?: string | undefined;
  children?: ReactNode;
}

export function ErrorState({ title, message, children }: ErrorStateProps) {
  return (
    <div role="alert" className="max-w-xl rounded-lg border border-line bg-surface p-6">
      <h2 className="text-base font-semibold text-danger">{title}</h2>
      {message ? <p className="mt-2 text-muted">{message}</p> : null}
      {children ? <div className="mt-4 flex gap-2">{children}</div> : null}
    </div>
  );
}
