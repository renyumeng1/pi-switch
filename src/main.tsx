import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';

import { AppProviders } from './app/AppProviders';
import { AppRouter } from './app/router';
import { createBootstrapTransport } from './lib/bootstrap/createBootstrapTransport';
import './styles.css';

const rootElement = document.getElementById('root');

if (!rootElement) {
  throw new Error('Application root is missing.');
}

async function startApplication(applicationRoot: HTMLElement) {
  const transport = await createBootstrapTransport();

  createRoot(applicationRoot).render(
    <StrictMode>
      <AppProviders transport={transport}>
        <AppRouter />
      </AppProviders>
    </StrictMode>,
  );
}

void startApplication(rootElement);
