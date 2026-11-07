import { Link, isRouteErrorResponse, useRouteError } from 'react-router';
import { ErrorState } from './ErrorState';

export const buttonClass =
  'inline-flex items-center rounded-md border border-line bg-surface-2 px-3 py-1.5 text-fg hover:border-accent';

function describe(error: unknown): string {
  if (isRouteErrorResponse(error)) return `${error.status} ${error.statusText}`;
  if (error instanceof Error) return error.message;
  return 'Unknown error';
}

export function RouteError() {
  const error = useRouteError();
  return (
    <ErrorState title="Something went wrong" message={describe(error)}>
      <button type="button" className={buttonClass} onClick={() => window.location.reload()}>
        Reload
      </button>
      <Link to="/overview" className={buttonClass}>
        Go to Overview
      </Link>
    </ErrorState>
  );
}

export function NotFound() {
  return (
    <ErrorState title="Page not found" message="That page does not exist.">
      <Link to="/overview" className={buttonClass}>
        Go to Overview
      </Link>
    </ErrorState>
  );
}
