import type { AppBootstrapDto, ModelInventoryDto, PiDetection } from '../bindings/generated';
import type { BootstrapTransport } from '../lib/bootstrap/transport';

export function bootstrapFixture(detection: PiDetection = 'available'): AppBootstrapDto {
  const available = detection === 'available';

  return {
    appVersion: '0.1.0',
    environment: 'test',
    piContext: {
      detection,
      version: available ? '0.82.0' : null,
      projectLabel: available ? 'pi-switch' : null,
      projectPathLabel: available ? 'safe-project-label' : null,
      trusted: available ? true : null,
      effectiveModelLabel: available ? 'Claude Sonnet 4' : null,
      effectiveThinkingLevel: 'medium',
      scope: available ? 'project' : 'unavailable',
    },
    recoveryRequired: false,
    diagnosticsCount: available ? 0 : 1,
  };
}

export function resolvedTransport(data: AppBootstrapDto = bootstrapFixture()): BootstrapTransport {
  const inventory = modelInventoryFixture(data);
  return {
    getBootstrap: () => Promise.resolve(data),
    getModelInventory: () => Promise.resolve(inventory),
    refreshModelInventory: () => Promise.resolve(inventory),
    switchModel: (input) =>
      Promise.resolve({
        operationId: 'fixture-switch',
        inventory: {
          ...inventory,
          piContext: {
            ...data.piContext,
            effectiveModelLabel: `${input.provider} / ${input.modelId}`,
            scope: input.scope,
          },
          models: inventory.models.map((model) => {
            const selected = model.provider === input.provider && model.modelId === input.modelId;
            return {
              ...model,
              currentGlobal: input.scope === 'global' ? selected : model.currentGlobal,
              currentProject: input.scope === 'project' ? selected : model.currentProject,
              currentEffective: selected,
            };
          }),
        },
      }),
    setThinkingLevel: (input) =>
      Promise.resolve({
        operationId: 'fixture-thinking-level',
        inventory: {
          ...inventory,
          piContext: {
            ...data.piContext,
            effectiveThinkingLevel: input.level,
          },
          globalThinkingLevel:
            input.scope === 'global' ? input.level : inventory.globalThinkingLevel,
          projectThinkingLevel:
            input.scope === 'project' ? input.level : inventory.projectThinkingLevel,
        },
      }),
    upsertModelProfile: (input) =>
      Promise.resolve({
        operationId: 'fixture-profile-upsert',
        inventory: {
          ...inventory,
          managedProfiles: [
            {
              id: input.profileId ?? '00000000-0000-4000-8000-000000000001',
              provider: input.provider,
              modelId: input.modelId,
              displayName: input.displayName,
              baseUrl: input.baseUrl,
              apiKind: input.apiKind,
              authHeader: input.authHeader,
              reasoning: input.reasoning,
              images: input.images,
              maxMapsToUltra: input.maxMapsToUltra,
              contextWindow: input.contextWindow,
              maxTokens: input.maxTokens,
              credentialState: 'commandReference',
              sortOrder: 0,
              inSync: true,
            },
          ],
        },
      }),
    deleteModelProfile: () =>
      Promise.resolve({
        operationId: 'fixture-profile-delete',
        inventory: { ...inventory, managedProfiles: [] },
      }),
    reorderModelProfiles: () => Promise.resolve(inventory),
  };
}

export function rejectedTransport(error: Error): BootstrapTransport {
  return {
    getBootstrap: () => Promise.reject(error),
    getModelInventory: () => Promise.reject(error),
    refreshModelInventory: () => Promise.reject(error),
    switchModel: () => Promise.reject(error),
    setThinkingLevel: () => Promise.reject(error),
    upsertModelProfile: () => Promise.reject(error),
    deleteModelProfile: () => Promise.reject(error),
    reorderModelProfiles: () => Promise.reject(error),
  };
}

export function modelInventoryFixture(
  data: AppBootstrapDto = bootstrapFixture(),
): ModelInventoryDto {
  const available = data.piContext.detection === 'available';
  return {
    piContext: data.piContext,
    globalRevision: available ? 'fixture-global' : null,
    projectRevision: available ? 'fixture-project' : null,
    globalThinkingLevel: available ? 'medium' : null,
    projectThinkingLevel: null,
    globalWritable: available,
    projectWritable: available && data.piContext.trusted === true,
    modelsRevision: available ? 'fixture-models' : null,
    profilesWritable: available,
    credentialStoreAvailable: available,
    models: available
      ? [
          {
            stableId: 'fixture-provider\u001ffixture-model',
            provider: 'fixture-provider',
            modelId: 'fixture-model',
            displayName: 'Fixture Model',
            apiKind: 'openai-responses',
            origin: 'custom',
            credentialState: 'environmentReference',
            available: true,
            contextWindowLabel: '128K',
            maxOutputLabel: '32K',
            thinking: true,
            images: false,
            maxMapsToUltra: true,
            currentGlobal: true,
            currentProject: false,
            currentEffective: true,
          },
        ]
      : [],
    managedProfiles: [],
    diagnostics: [],
  };
}
