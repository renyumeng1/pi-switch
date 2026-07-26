import { render, screen } from '@testing-library/react';

import { resolvedTransport } from '../test/fixtures';
import { AppProviders } from './AppProviders';

function BrokenView(): never {
  throw new Error('renderer-canary-secret');
}

describe('AppErrorBoundary', () => {
  it('shows a localized recovery action without rendering the internal error', () => {
    window.localStorage.setItem('pi-switch.locale', 'zh-CN');
    vi.spyOn(console, 'error').mockImplementation(() => undefined);

    render(
      <AppProviders transport={resolvedTransport()}>
        <BrokenView />
      </AppProviders>,
    );

    expect(screen.getByRole('alert')).toHaveTextContent('应用窗口无法恢复，请重新加载。');
    expect(screen.getByRole('button', { name: '重新加载' })).toBeVisible();
    expect(document.body).not.toHaveTextContent('renderer-canary-secret');
  });
});
