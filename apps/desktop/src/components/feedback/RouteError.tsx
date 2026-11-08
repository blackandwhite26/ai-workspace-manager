import { Link, isRouteErrorResponse, useRouteError } from 'react-router';
import { buttonClass } from '../ui/classes';
import { ErrorState } from './ErrorState';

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
