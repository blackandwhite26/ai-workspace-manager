import { render, screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';
import { ServicesProvider } from '../../services/ServicesProvider';
import { fakeServices } from '../../services/testing';
import { ServiceError, toServiceError, type Services } from '../../services/types';
import { AppStatus } from './AppStatus';

function renderWith(services: Services) {
  return render(
    <ServicesProvider services={services}>
      <AppStatus />
    </ServicesProvider>,
  );
}

describe('AppStatus', () => {
  it('shows the app and database schema versions', async () => {
    renderWith(
      fakeServices({
        getAppInfo: () =>
          Promise.resolve({
            appVersion: '1.2.3',
            schemaVersion: 6,
            databasePath: 'C:/data/awm.db',
          }),
      }),
    );
    expect(screen.getByText('Starting…')).toBeInTheDocument();
    expect(await screen.findByText('v1.2.3 · DB v6')).toBeInTheDocument();
  });

  it('labels the browser preview when there is no native side', async () => {
    renderWith(fakeServices());
    expect(await screen.findByText('Browser preview')).toBeInTheDocument();
  });

  it('shows a stable error code when the database is unavailable', async () => {
    renderWith(
      fakeServices({
        getAppInfo: () => Promise.reject(new ServiceError('schema_too_new', 'update the app')),
      }),
    );
    expect(await screen.findByRole('alert')).toHaveTextContent(
      'Database unavailable (schema_too_new)',
    );
  });
});

describe('toServiceError', () => {
  it('keeps the code and message of a native command error', () => {
    const e = toServiceError({ code: 'database', message: 'locked' });
    expect(e).toBeInstanceOf(ServiceError);
    expect([e.code, e.message]).toEqual(['database', 'locked']);
  });

  it('wraps anything else as unknown', () => {
    expect(toServiceError('boom').code).toBe('unknown');
    expect(toServiceError(new Error('x')).message).toBe('x');
  });
});
