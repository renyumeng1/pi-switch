import * as Tooltip from '@radix-ui/react-tooltip';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { useState, type ReactNode } from 'react';

import { AppErrorBoundary } from './AppErrorBoundary';
import { BootstrapTransportProvider } from '../lib/bootstrap/BootstrapTransportContext';
import type { BootstrapTransport } from '../lib/bootstrap/transport';
import { LocaleProvider } from '../lib/i18n/LocaleContext';
import { ThemeProvider } from '../lib/theme/ThemeContext';

interface AppProvidersProps {
  children: ReactNode;
  transport: BootstrapTransport;
}

export function AppProviders({ children, transport }: AppProvidersProps) {
  const [queryClient] = useState(
    () =>
      new QueryClient({
        defaultOptions: {
          queries: { refetchOnWindowFocus: false },
          mutations: { retry: false },
        },
      }),
  );

  return (
    <BootstrapTransportProvider value={transport}>
      <QueryClientProvider client={queryClient}>
        <ThemeProvider>
          <LocaleProvider>
            <AppErrorBoundary>
              <Tooltip.Provider delayDuration={450}>{children}</Tooltip.Provider>
            </AppErrorBoundary>
          </LocaleProvider>
        </ThemeProvider>
      </QueryClientProvider>
    </BootstrapTransportProvider>
  );
}
