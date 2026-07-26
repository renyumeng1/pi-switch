import { render, screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { resolvedTransport } from '../test/fixtures';
import { AppProviders } from './AppProviders';
import { AppRouter, router } from './router';

const destinations = [
  ['Overview', 'Overview'],
  ['Models', 'Models'],
  ['Packages', 'Packages'],
  ['Prompts', 'Prompts'],
  ['Skills', 'Skills'],
  ['MCP', 'MCP'],
  ['Gateway', 'Gateway'],
  ['Usage', 'Usage'],
  ['Sessions', 'Sessions'],
  ['Sync', 'Sync'],
  ['Settings & Recovery', 'Settings & Recovery'],
] as const;

describe('application routes', () => {
  it('exposes all Pi-only destinations to keyboard navigation', async () => {
    window.localStorage.setItem('pi-switch.locale', 'en-US');
    await router.navigate({ to: '/' });
    const user = userEvent.setup();

    render(
      <AppProviders transport={resolvedTransport()}>
        <AppRouter />
      </AppProviders>,
    );

    const navigation = await screen.findByRole('navigation', { name: 'Primary navigation' });
    expect(within(navigation).getAllByRole('link')).toHaveLength(11);

    for (const [linkName, headingName] of destinations) {
      const link = within(navigation).getByRole('link', { name: linkName });
      link.focus();
      expect(link).toHaveFocus();
      await user.keyboard('{Enter}');
      expect(await screen.findByRole('heading', { level: 1, name: headingName })).toBeVisible();
      expect(link).toHaveAttribute('aria-current', 'page');
    }
  });
});
