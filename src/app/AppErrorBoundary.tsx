import { Component, type ErrorInfo, type ReactNode } from 'react';

import { useLocale } from '../lib/i18n/LocaleContext';

interface AppErrorBoundaryProps {
  children: ReactNode;
}

interface AppErrorBoundaryState {
  failed: boolean;
}

function LocalizedFatalFallback() {
  const { t } = useLocale();

  return (
    <main className="fatal-boundary" role="alert">
      <h1>{t('app.name')}</h1>
      <p>{t('error.boundaryMessage')}</p>
      <button
        type="button"
        className="button button-primary"
        onClick={() => window.location.reload()}
      >
        {t('error.reload')}
      </button>
    </main>
  );
}

export class AppErrorBoundary extends Component<AppErrorBoundaryProps, AppErrorBoundaryState> {
  state: AppErrorBoundaryState = { failed: false };

  static getDerivedStateFromError(): AppErrorBoundaryState {
    return { failed: true };
  }

  componentDidCatch(_error: Error, _info: ErrorInfo) {
    // Renderer errors are intentionally not serialized into user-visible output.
    void _error;
    void _info;
  }

  render() {
    if (this.state.failed) {
      return <LocalizedFatalFallback />;
    }
    return this.props.children;
  }
}
