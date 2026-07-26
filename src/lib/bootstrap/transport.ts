import {
  commands,
  type AppBootstrapDto,
  type AppErrorDto,
  type DeleteModelProfileInputDto,
  type ModelInventoryDto,
  type ModelProfileMutationResultDto,
  type ReorderModelProfilesInputDto,
  type Result,
  type SetThinkingLevelInputDto,
  type SetThinkingLevelResultDto,
  type SwitchModelInputDto,
  type SwitchModelResultDto,
  type UpsertModelProfileInputDto,
} from '../../bindings/generated';

export interface BootstrapTransport {
  getBootstrap(): Promise<AppBootstrapDto>;
  getModelInventory(): Promise<ModelInventoryDto>;
  refreshModelInventory(): Promise<ModelInventoryDto>;
  switchModel(input: SwitchModelInputDto): Promise<SwitchModelResultDto>;
  setThinkingLevel(input: SetThinkingLevelInputDto): Promise<SetThinkingLevelResultDto>;
  upsertModelProfile(input: UpsertModelProfileInputDto): Promise<ModelProfileMutationResultDto>;
  deleteModelProfile(input: DeleteModelProfileInputDto): Promise<ModelProfileMutationResultDto>;
  reorderModelProfiles(input: ReorderModelProfilesInputDto): Promise<ModelInventoryDto>;
}

export class AppCommandError extends Error {
  readonly code: string;
  readonly field: string | null;
  readonly retryable: boolean;
  readonly diagnosticId: string | null;

  constructor(error: AppErrorDto) {
    super(error.message);
    this.name = 'AppCommandError';
    this.code = error.code;
    this.field = error.field;
    this.retryable = error.retryable;
    this.diagnosticId = error.diagnosticId;
  }
}

export class TauriBootstrapTransport implements BootstrapTransport {
  async getBootstrap(): Promise<AppBootstrapDto> {
    return unwrap(await commands.getAppBootstrap());
  }

  async getModelInventory(): Promise<ModelInventoryDto> {
    return unwrap(await commands.getModelInventory());
  }

  async refreshModelInventory(): Promise<ModelInventoryDto> {
    return unwrap(await commands.refreshModelInventory());
  }

  async switchModel(input: SwitchModelInputDto): Promise<SwitchModelResultDto> {
    return unwrap(await commands.switchModel(input));
  }

  async setThinkingLevel(input: SetThinkingLevelInputDto): Promise<SetThinkingLevelResultDto> {
    return unwrap(await commands.setThinkingLevel(input));
  }

  async upsertModelProfile(
    input: UpsertModelProfileInputDto,
  ): Promise<ModelProfileMutationResultDto> {
    return unwrap(await commands.upsertModelProfile(input));
  }

  async deleteModelProfile(
    input: DeleteModelProfileInputDto,
  ): Promise<ModelProfileMutationResultDto> {
    return unwrap(await commands.deleteModelProfile(input));
  }

  async reorderModelProfiles(input: ReorderModelProfilesInputDto): Promise<ModelInventoryDto> {
    return unwrap(await commands.reorderModelProfiles(input));
  }
}

function unwrap<T>(result: Result<T, AppErrorDto>): T {
  if (result.status === 'error') {
    throw new AppCommandError(result.error);
  }
  return result.data;
}
