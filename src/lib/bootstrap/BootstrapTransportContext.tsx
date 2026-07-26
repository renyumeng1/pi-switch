import { createContext, useContext } from 'react';

import type { BootstrapTransport } from './transport';

const BootstrapTransportContext = createContext<BootstrapTransport | null>(null);

export const BootstrapTransportProvider = BootstrapTransportContext.Provider;

export function useBootstrapTransport(): BootstrapTransport {
  const transport = useContext(BootstrapTransportContext);
  if (!transport) {
    throw new Error('Bootstrap transport is not available.');
  }
  return transport;
}
