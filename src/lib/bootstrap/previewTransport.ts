import { z } from 'zod';

import type {
  AppBootstrapDto,
  CredentialState,
  DeleteModelProfileInputDto,
  ModelInventoryDto,
  ModelOptionDto,
  ModelProfileDto,
  ModelProfileMutationResultDto,
  ReorderModelProfilesInputDto,
  SetThinkingLevelInputDto,
  SetThinkingLevelResultDto,
  SwitchModelInputDto,
  SwitchModelResultDto,
  ThinkingLevel,
  UpsertModelProfileInputDto,
} from '../../bindings/generated';
import type { BootstrapTransport } from './transport';
import { AppCommandError } from './transport';

const scenarioSchema = z.enum([
  'missing',
  'checking',
  'available',
  'unsupported',
  'permissionDenied',
  'recovery',
  'error',
]);

type PreviewScenario = z.infer<typeof scenarioSchema>;

const baseFixture: AppBootstrapDto = {
  appVersion: '0.1.0',
  environment: 'development',
  piContext: {
    detection: 'missing',
    version: null,
    projectLabel: null,
    projectPathLabel: null,
    trusted: null,
    effectiveModelLabel: null,
    effectiveThinkingLevel: 'medium',
    scope: 'unavailable',
  },
  recoveryRequired: false,
  diagnosticsCount: 1,
};

function scenarioFromSearch(search: string): PreviewScenario {
  const requested = new URLSearchParams(search).get('scenario') ?? 'missing';
  const parsed = scenarioSchema.safeParse(requested);
  return parsed.success ? parsed.data : 'missing';
}

function fixtureForScenario(scenario: PreviewScenario): AppBootstrapDto {
  switch (scenario) {
    case 'checking':
      return {
        ...baseFixture,
        piContext: { ...baseFixture.piContext, detection: 'checking' },
        diagnosticsCount: 0,
      };
    case 'available':
      return {
        ...baseFixture,
        piContext: {
          detection: 'available',
          version: '0.82.0',
          projectLabel: 'pi-switch',
          projectPathLabel: 'E:/Workspace/pi-switch',
          trusted: true,
          effectiveModelLabel: 'Claude Sonnet 4',
          effectiveThinkingLevel: 'medium',
          scope: 'project',
        },
        diagnosticsCount: 0,
      };
    case 'unsupported':
      return {
        ...baseFixture,
        piContext: {
          ...baseFixture.piContext,
          detection: 'unsupported',
          version: '0.90.0',
          scope: 'global',
        },
      };
    case 'permissionDenied':
      return {
        ...baseFixture,
        piContext: {
          ...baseFixture.piContext,
          detection: 'permissionDenied',
          projectLabel: 'private-project',
          projectPathLabel: 'E:/Workspace/private-project',
          trusted: false,
          scope: 'project',
        },
      };
    case 'recovery':
      return {
        ...baseFixture,
        piContext: {
          detection: 'available',
          version: '0.82.0',
          projectLabel: 'pi-switch',
          projectPathLabel: 'E:/Workspace/pi-switch',
          trusted: true,
          effectiveModelLabel: 'Claude Sonnet 4',
          effectiveThinkingLevel: 'medium',
          scope: 'project',
        },
        recoveryRequired: true,
        diagnosticsCount: 1,
      };
    case 'error':
    case 'missing':
      return baseFixture;
  }
}

export class PreviewBootstrapTransport implements BootstrapTransport {
  readonly #scenario: PreviewScenario;
  #globalRevision = 1;
  #projectRevision = 1;
  #modelsRevision = 1;
  #globalModel = { provider: 'ccswitch-gpt', modelId: 'gpt-5.4' };
  #projectModel: { provider: string; modelId: string } | null = null;
  #globalThinkingLevel: ThinkingLevel = 'medium';
  #projectThinkingLevel: ThinkingLevel | null = null;
  #profiles: ModelProfileDto[] = [
    {
      id: '00000000-0000-4000-8000-000000000001',
      provider: 'pi-switch-openai',
      modelId: 'gpt-5.4-mini',
      displayName: 'GPT 5.4 Mini',
      baseUrl: 'https://api.openai.com/v1',
      apiKind: 'openai-responses',
      authHeader: true,
      reasoning: true,
      images: true,
      maxMapsToUltra: true,
      contextWindow: 272000,
      maxTokens: 32768,
      credentialState: 'commandReference',
      sortOrder: 0,
      inSync: true,
    },
  ];

  constructor(search: string) {
    this.#scenario = scenarioFromSearch(search);
  }

  async getBootstrap(): Promise<AppBootstrapDto> {
    await new Promise((resolve) => window.setTimeout(resolve, 120));
    if (this.#scenario === 'error') {
      throw new AppCommandError({
        code: 'bootstrap.preview_failure',
        message: 'The application state could not be loaded.',
        field: null,
        operationId: null,
        retryable: true,
        diagnosticId: 'preview-diagnostic',
      });
    }
    const fixture = fixtureForScenario(this.#scenario);
    if (fixture.piContext.detection !== 'available') {
      return fixture;
    }
    const effective = this.#projectModel ?? this.#globalModel;
    return {
      ...fixture,
      piContext: {
        ...fixture.piContext,
        effectiveModelLabel: `${effective.provider} / ${effective.modelId}`,
        effectiveThinkingLevel: this.#projectThinkingLevel ?? this.#globalThinkingLevel,
        scope: this.#projectModel ? 'project' : 'global',
      },
    };
  }

  async getModelInventory(): Promise<ModelInventoryDto> {
    await new Promise((resolve) => window.setTimeout(resolve, 120));
    if (this.#scenario === 'error') {
      throw previewError();
    }
    const bootstrap = await this.getBootstrap();
    const available = bootstrap.piContext.detection === 'available';
    const models = available
      ? [
          previewModel('ccswitch-gpt', 'gpt-5.4', 'GPT 5.4', 'environmentReference'),
          previewModel('ccswitch-gpt', 'gpt-5.6-sol', 'GPT 5.6 Sol', 'environmentReference'),
          previewModel('deepseek', 'deepseek-v4-pro', 'DeepSeek V4 Pro', 'literalPresent'),
          ...this.#profiles.map(profileModel),
        ].map((model) => ({
          ...model,
          currentGlobal:
            model.provider === this.#globalModel.provider &&
            model.modelId === this.#globalModel.modelId,
          currentProject:
            model.provider === this.#projectModel?.provider &&
            model.modelId === this.#projectModel.modelId,
          currentEffective:
            model.provider === (this.#projectModel ?? this.#globalModel).provider &&
            model.modelId === (this.#projectModel ?? this.#globalModel).modelId,
        }))
      : [];

    return {
      piContext: bootstrap.piContext,
      globalRevision: available ? `preview-global-${this.#globalRevision}` : null,
      projectRevision: available ? `preview-project-${this.#projectRevision}` : null,
      globalThinkingLevel: available ? this.#globalThinkingLevel : null,
      projectThinkingLevel: available ? this.#projectThinkingLevel : null,
      globalWritable: available,
      projectWritable: available && bootstrap.piContext.trusted === true,
      modelsRevision: available ? `preview-models-${this.#modelsRevision}` : null,
      profilesWritable: available,
      credentialStoreAvailable: available,
      models,
      managedProfiles: available ? this.#profiles.map((profile) => ({ ...profile })) : [],
      diagnostics: available
        ? models.some((model) => model.credentialState === 'literalPresent')
          ? [
              {
                code: 'pi.models.literal_credential',
                message: 'A custom provider contains a literal credential.',
                severity: 'warning',
              },
            ]
          : []
        : [
            {
              code: 'pi.missing',
              message: 'Pi was not found in the configured path or PATH.',
              severity: 'warning',
            },
          ],
    };
  }

  async refreshModelInventory(): Promise<ModelInventoryDto> {
    return this.getModelInventory();
  }

  async switchModel(input: SwitchModelInputDto): Promise<SwitchModelResultDto> {
    const inventory = await this.getModelInventory();
    const revision =
      input.scope === 'project' ? inventory.projectRevision : inventory.globalRevision;
    if (revision !== input.sourceRevision) {
      throw new AppCommandError({
        code: 'config.external_change',
        message: 'The Pi configuration changed. Reload it before trying again.',
        field: null,
        operationId: null,
        retryable: true,
        diagnosticId: null,
      });
    }
    const model = inventory.models.find(
      (candidate) =>
        candidate.provider === input.provider &&
        candidate.modelId === input.modelId &&
        candidate.available,
    );
    if (!model || input.scope === 'unavailable') {
      throw new AppCommandError({
        code: 'model.unavailable',
        message: 'The selected model is not available to Pi.',
        field: null,
        operationId: null,
        retryable: false,
        diagnosticId: null,
      });
    }
    if (input.scope === 'project') {
      this.#projectModel = { provider: input.provider, modelId: input.modelId };
      this.#projectRevision += 1;
    } else {
      this.#globalModel = { provider: input.provider, modelId: input.modelId };
      this.#globalRevision += 1;
    }
    return {
      operationId: 'preview-model-switch',
      inventory: await this.getModelInventory(),
    };
  }

  async setThinkingLevel(input: SetThinkingLevelInputDto): Promise<SetThinkingLevelResultDto> {
    const inventory = await this.getModelInventory();
    const revision =
      input.scope === 'project' ? inventory.projectRevision : inventory.globalRevision;
    if (revision !== input.sourceRevision) {
      throw previewProfileError('config.external_change', 'The settings source changed.');
    }
    if (input.scope === 'unavailable') {
      throw previewProfileError('config.scope_read_only', 'The selected scope is read-only.');
    }
    if (input.scope === 'project') {
      this.#projectThinkingLevel = input.level;
      this.#projectRevision += 1;
    } else {
      this.#globalThinkingLevel = input.level;
      this.#globalRevision += 1;
    }
    return {
      operationId: 'preview-thinking-level',
      inventory: await this.getModelInventory(),
    };
  }

  async upsertModelProfile(
    input: UpsertModelProfileInputDto,
  ): Promise<ModelProfileMutationResultDto> {
    const inventory = await this.getModelInventory();
    if (inventory.modelsRevision !== input.sourceRevision) {
      throw previewProfileError('config.external_change', 'The profile source changed.');
    }
    const existingIndex = input.profileId
      ? this.#profiles.findIndex((profile) => profile.id === input.profileId)
      : -1;
    if (input.profileId && existingIndex < 0) {
      throw previewProfileError('profile.missing', 'The managed profile no longer exists.');
    }
    if (!input.profileId && !input.credential) {
      throw previewProfileError('profile.invalid', 'A credential is required.', 'credential');
    }
    const profile: ModelProfileDto = {
      id:
        input.profileId ??
        `00000000-0000-4000-8000-${String(this.#profiles.length + 2).padStart(12, '0')}`,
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
      sortOrder:
        existingIndex >= 0
          ? (this.#profiles[existingIndex]?.sortOrder ?? 0)
          : this.#profiles.length,
      inSync: true,
    };
    if (existingIndex >= 0) {
      this.#profiles = this.#profiles.map((candidate, index) =>
        index === existingIndex ? profile : candidate,
      );
    } else {
      this.#profiles = [...this.#profiles, profile];
    }
    this.#modelsRevision += 1;
    return {
      operationId: 'preview-profile-upsert',
      inventory: await this.getModelInventory(),
    };
  }

  async deleteModelProfile(
    input: DeleteModelProfileInputDto,
  ): Promise<ModelProfileMutationResultDto> {
    const inventory = await this.getModelInventory();
    if (inventory.modelsRevision !== input.sourceRevision) {
      throw previewProfileError('config.external_change', 'The profile source changed.');
    }
    const profile = this.#profiles.find((candidate) => candidate.id === input.profileId);
    if (!profile) {
      throw previewProfileError('profile.missing', 'The managed profile no longer exists.');
    }
    if (
      [this.#globalModel, this.#projectModel].some(
        (model) => model?.provider === profile.provider && model.modelId === profile.modelId,
      )
    ) {
      throw previewProfileError('profile.active', 'Switch away from this profile first.');
    }
    this.#profiles = this.#profiles
      .filter((candidate) => candidate.id !== input.profileId)
      .map((candidate, index) => ({ ...candidate, sortOrder: index }));
    this.#modelsRevision += 1;
    return {
      operationId: 'preview-profile-delete',
      inventory: await this.getModelInventory(),
    };
  }

  async reorderModelProfiles(input: ReorderModelProfilesInputDto): Promise<ModelInventoryDto> {
    const byId = new Map(this.#profiles.map((profile) => [profile.id, profile]));
    if (
      input.profileIds.length !== this.#profiles.length ||
      input.profileIds.some((id) => !byId.has(id))
    ) {
      throw previewProfileError('profile.order_invalid', 'Reload the profiles before reordering.');
    }
    this.#profiles = input.profileIds.flatMap((id, index) => {
      const profile = byId.get(id);
      return profile ? [{ ...profile, sortOrder: index }] : [];
    });
    return this.getModelInventory();
  }
}

function previewModel(
  provider: string,
  modelId: string,
  displayName: string,
  credentialState: CredentialState,
): ModelOptionDto {
  return {
    stableId: `${provider}\u001f${modelId}`,
    provider,
    modelId,
    displayName,
    apiKind: provider === 'deepseek' ? 'openai-completions' : 'openai-responses',
    origin: 'custom',
    credentialState,
    available: true,
    contextWindowLabel: '272K',
    maxOutputLabel: '128K',
    thinking: true,
    images: true,
    maxMapsToUltra: modelId === 'gpt-5.6-sol',
    currentGlobal: false,
    currentProject: false,
    currentEffective: false,
  };
}

function profileModel(profile: ModelProfileDto): ModelOptionDto {
  return {
    stableId: `${profile.provider}\u001f${profile.modelId}`,
    provider: profile.provider,
    modelId: profile.modelId,
    displayName: profile.displayName,
    apiKind: profile.apiKind,
    origin: 'custom',
    credentialState: profile.credentialState,
    available: profile.inSync,
    contextWindowLabel: profile.contextWindow ? String(profile.contextWindow) : null,
    maxOutputLabel: profile.maxTokens ? String(profile.maxTokens) : null,
    thinking: profile.reasoning,
    images: profile.images,
    maxMapsToUltra: profile.maxMapsToUltra,
    currentGlobal: false,
    currentProject: false,
    currentEffective: false,
  };
}

function previewError(): AppCommandError {
  return new AppCommandError({
    code: 'bootstrap.preview_failure',
    message: 'The application state could not be loaded.',
    field: null,
    operationId: null,
    retryable: true,
    diagnosticId: 'preview-diagnostic',
  });
}

function previewProfileError(code: string, message: string, field: string | null = null) {
  return new AppCommandError({
    code,
    message,
    field,
    operationId: null,
    retryable: code === 'config.external_change',
    diagnosticId: null,
  });
}
