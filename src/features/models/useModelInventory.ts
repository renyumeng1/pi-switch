import { useMutation, useQuery, useQueryClient, type QueryClient } from '@tanstack/react-query';

import type {
  AppBootstrapDto,
  DeleteModelProfileInputDto,
  ModelInventoryDto,
  ReorderModelProfilesInputDto,
  SetThinkingLevelInputDto,
  SwitchModelInputDto,
  UpsertModelProfileInputDto,
} from '../../bindings/generated';
import { bootstrapQueryKey } from '../../lib/bootstrap/useBootstrapQuery';
import { AppCommandError } from '../../lib/bootstrap/transport';
import { useBootstrapTransport } from '../../lib/bootstrap/BootstrapTransportContext';

export const modelInventoryQueryKey = ['model-inventory'] as const;

function seedInventoryCaches(queryClient: QueryClient, inventory: ModelInventoryDto) {
  queryClient.setQueryData(modelInventoryQueryKey, inventory);
  queryClient.setQueryData<AppBootstrapDto>(bootstrapQueryKey, (old) =>
    old
      ? {
          ...old,
          piContext: inventory.piContext,
          diagnosticsCount: inventory.diagnostics.length,
        }
      : old,
  );
}

async function resyncOnExternalChange(queryClient: QueryClient, error: unknown) {
  if (error instanceof AppCommandError && error.code === 'config.external_change') {
    await queryClient.invalidateQueries({ queryKey: modelInventoryQueryKey });
  }
}

export function useModelInventoryQuery() {
  const transport = useBootstrapTransport();
  return useQuery({
    queryKey: modelInventoryQueryKey,
    queryFn: () => transport.getModelInventory(),
    retry: false,
    staleTime: 10_000,
  });
}

export function useRefreshModelInventory() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return () =>
    queryClient.fetchQuery({
      queryKey: modelInventoryQueryKey,
      queryFn: () => transport.refreshModelInventory(),
      retry: false,
    });
}

export function useSwitchModelMutation() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: SwitchModelInputDto) => transport.switchModel(input),
    onSuccess: (result) => {
      seedInventoryCaches(queryClient, result.inventory);
    },
    onError: (error) => resyncOnExternalChange(queryClient, error),
  });
}

export function useSetThinkingLevelMutation() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: SetThinkingLevelInputDto) => transport.setThinkingLevel(input),
    onSuccess: (result) => {
      seedInventoryCaches(queryClient, result.inventory);
    },
    onError: (error) => resyncOnExternalChange(queryClient, error),
  });
}

export function useUpsertModelProfileMutation() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: UpsertModelProfileInputDto) => transport.upsertModelProfile(input),
    onSuccess: (result) => {
      seedInventoryCaches(queryClient, result.inventory);
    },
    onError: (error) => resyncOnExternalChange(queryClient, error),
  });
}

export function useDeleteModelProfileMutation() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: DeleteModelProfileInputDto) => transport.deleteModelProfile(input),
    onSuccess: (result) => {
      seedInventoryCaches(queryClient, result.inventory);
    },
    onError: (error) => resyncOnExternalChange(queryClient, error),
  });
}

export function useReorderModelProfilesMutation() {
  const transport = useBootstrapTransport();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (input: ReorderModelProfilesInputDto) => transport.reorderModelProfiles(input),
    onSuccess: (inventory) => {
      seedInventoryCaches(queryClient, inventory);
    },
  });
}
