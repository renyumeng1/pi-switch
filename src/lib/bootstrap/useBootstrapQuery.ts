import { useQuery } from '@tanstack/react-query';

import { useBootstrapTransport } from './BootstrapTransportContext';

export const bootstrapQueryKey = ['app-bootstrap'] as const;

export function useBootstrapQuery() {
  const transport = useBootstrapTransport();
  return useQuery({
    queryKey: bootstrapQueryKey,
    queryFn: () => transport.getBootstrap(),
    retry: false,
    staleTime: 15_000,
  });
}
