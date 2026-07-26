import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';

import { SettingsPage } from '../features/settings/SettingsPage';
import { resolvedTransport } from '../test/fixtures';
import { AppProviders } from './AppProviders';

describe('application preferences', () => {
  it('updates locale and theme without remounting the page', async () => {
    window.localStorage.setItem('pi-switch.locale', 'zh-CN');
    const user = userEvent.setup();
    render(
      <AppProviders transport={resolvedTransport()}>
        <SettingsPage />
      </AppProviders>,
    );

    expect(await screen.findByRole('heading', { level: 1, name: '设置与恢复' })).toBeVisible();
    await user.selectOptions(screen.getByLabelText('语言'), 'en-US');
    expect(screen.getByRole('heading', { level: 1, name: 'Settings & Recovery' })).toBeVisible();
    expect(document.documentElement).toHaveAttribute('lang', 'en-US');

    await user.selectOptions(screen.getByLabelText('Appearance'), 'dark');
    expect(document.documentElement).toHaveAttribute('data-theme', 'dark');
    expect(window.localStorage.getItem('pi-switch.theme')).toBe('dark');
  });
});
