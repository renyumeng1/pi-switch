import { render, screen } from '@testing-library/react';
import { Package } from 'lucide-react';

import { AppProviders } from '../../app/AppProviders';
import type { BootstrapTransport } from '../../lib/bootstrap/transport';
import { bootstrapFixture, rejectedTransport, resolvedTransport } from '../../test/fixtures';
import { ResourceStatePage } from './ResourceStatePage';

function renderResource(transport: BootstrapTransport) {
  window.localStorage.setItem('pi-switch.locale', 'en-US');
  return render(
    <AppProviders transport={transport}>
      <ResourceStatePage titleKey="page.packages" icon={Package} />
    </AppProviders>,
  );
}

describe('ResourceStatePage', () => {
  it('reserves a stable loading state while bootstrap is pending', () => {
    const transport: BootstrapTransport = {
      ...resolvedTransport(),
      getBootstrap: () => new Promise(() => undefined),
    };

    renderResource(transport);

    expect(screen.getByText('Reading the current state')).toBeVisible();
  });

  it.each([
    ['missing', 'Pi was not detected'],
    ['unsupported', 'The current state is read-only'],
    ['permissionDenied', 'This project has not granted write access'],
    ['available', 'There is no data to display'],
  ] as const)('renders the %s capability state truthfully', async (detection, message) => {
    renderResource(resolvedTransport(bootstrapFixture(detection)));

    expect(await screen.findByText(message)).toBeVisible();
  });

  it('uses a stable message and never renders a rejected transport secret', async () => {
    renderResource(rejectedTransport(new Error('transport-canary-secret')));

    expect(await screen.findByText('Application state could not be loaded')).toBeVisible();
    expect(document.body).not.toHaveTextContent('transport-canary-secret');
  });
});
