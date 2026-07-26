import {
  AlertTriangle,
  ArrowDown,
  ArrowUp,
  ArrowRightLeft,
  Check,
  CheckCircle2,
  CircleDashed,
  Copy,
  LockKeyhole,
  Pencil,
  Plus,
  Search,
  ShieldCheck,
} from 'lucide-react';
import { useMemo, useState } from 'react';

import type {
  CredentialState,
  DiagnosticDto,
  ModelOrigin,
  ModelProfileDto,
  Scope,
  ThinkingLevel,
  UpsertModelProfileInputDto,
} from '../../bindings/generated';
import { IconButton } from '../../components/IconButton';
import { PageHeader } from '../../components/PageHeader';
import { RefreshButton } from '../../components/RefreshButton';
import { StatePanel } from '../../components/StatePanel';
import { StatusBadge, type StatusTone } from '../../components/StatusBadge';
import { AppCommandError } from '../../lib/bootstrap/transport';
import { useBootstrapQuery } from '../../lib/bootstrap/useBootstrapQuery';
import { useLocale } from '../../lib/i18n/LocaleContext';
import type { TranslationKey } from '../../lib/i18n/translations';
import { ModelProfileSheet, type ProfileEditorMode } from './ModelProfileSheet';
import {
  useDeleteModelProfileMutation,
  useModelInventoryQuery,
  useRefreshModelInventory,
  useReorderModelProfilesMutation,
  useSetThinkingLevelMutation,
  useSwitchModelMutation,
  useUpsertModelProfileMutation,
} from './useModelInventory';

type WritableScope = Exclude<Scope, 'unavailable'>;

interface ProfileEditorState {
  mode: ProfileEditorMode;
  profile: ModelProfileDto | null;
}

const thinkingLevels = [
  'off',
  'minimal',
  'low',
  'medium',
  'high',
  'xhigh',
  'max',
] as const satisfies readonly ThinkingLevel[];

function thinkingLevelKey(level: ThinkingLevel): TranslationKey {
  switch (level) {
    case 'off':
      return 'models.thinkingLevel.off';
    case 'minimal':
      return 'models.thinkingLevel.minimal';
    case 'low':
      return 'models.thinkingLevel.low';
    case 'medium':
      return 'models.thinkingLevel.medium';
    case 'high':
      return 'models.thinkingLevel.high';
    case 'xhigh':
      return 'models.thinkingLevel.xhigh';
    case 'max':
      return 'models.thinkingLevel.max';
  }
}

function credentialPresentation(state: CredentialState): {
  key: TranslationKey;
  tone: StatusTone;
} {
  switch (state) {
    case 'external':
      return { key: 'models.credential.external', tone: 'neutral' };
    case 'missing':
      return { key: 'models.credential.missing', tone: 'warning' };
    case 'environmentReference':
      return { key: 'models.credential.environment', tone: 'info' };
    case 'commandReference':
      return { key: 'models.credential.command', tone: 'healthy' };
    case 'literalPresent':
      return { key: 'models.credential.literal', tone: 'warning' };
  }
}

function originKey(origin: ModelOrigin): TranslationKey {
  switch (origin) {
    case 'builtIn':
      return 'models.origin.builtIn';
    case 'custom':
      return 'models.origin.custom';
    case 'configuredReference':
      return 'models.origin.configured';
  }
}

function diagnosticKey(diagnostic: DiagnosticDto): TranslationKey {
  switch (diagnostic.code) {
    case 'pi.missing':
      return 'overview.piMissing';
    case 'pi.version_unsupported':
      return 'overview.piUnsupported';
    case 'pi.project_untrusted':
      return 'models.projectUntrusted';
    case 'pi.models_list_failed':
      return 'models.listFailed';
    case 'pi.models.literal_credential':
      return 'models.literalDiagnostic';
    case 'pi.models.api_unsupported':
      return 'models.apiUnsupported';
    default:
      return 'models.configDiagnostic';
  }
}

function mutationErrorKey(error: unknown): TranslationKey {
  if (!(error instanceof AppCommandError)) {
    return 'models.switchFailed';
  }
  switch (error.code) {
    case 'config.external_change':
      return 'models.externalChange';
    case 'config.recovery_required':
      return 'overview.recoveryTitle';
    case 'config.scope_read_only':
      return 'models.scopeReadOnly';
    case 'model.unavailable':
      return 'models.targetUnavailable';
    default:
      return 'models.switchFailed';
  }
}

function profileErrorKey(error: unknown, deleting: boolean): TranslationKey {
  if (!(error instanceof AppCommandError)) {
    return deleting ? 'models.profiles.deleteFailed' : 'models.profiles.saveFailed';
  }
  switch (error.code) {
    case 'config.external_change':
      return 'models.externalChange';
    case 'config.recovery_required':
      return 'overview.recoveryTitle';
    case 'profile.conflict':
      return 'models.profiles.conflict';
    case 'profile.active':
      return 'models.profiles.active';
    case 'profile.out_of_sync':
    case 'profile.missing':
      return 'models.profiles.outOfSync';
    case 'profile.secret_broker_unavailable':
      return 'models.profiles.brokerUnavailable';
    default:
      return deleting ? 'models.profiles.deleteFailed' : 'models.profiles.saveFailed';
  }
}

function thinkingErrorKey(error: unknown): TranslationKey {
  if (!(error instanceof AppCommandError)) return 'models.thinkingLevel.failed';
  switch (error.code) {
    case 'config.external_change':
      return 'models.externalChange';
    case 'config.recovery_required':
      return 'overview.recoveryTitle';
    case 'config.scope_read_only':
      return 'models.scopeReadOnly';
    default:
      return 'models.thinkingLevel.failed';
  }
}

export function ModelsPage() {
  const { t } = useLocale();
  const bootstrap = useBootstrapQuery();
  const inventory = useModelInventoryQuery();
  const refreshInventory = useRefreshModelInventory();
  const switchModel = useSwitchModelMutation();
  const setThinkingLevel = useSetThinkingLevelMutation();
  const upsertProfile = useUpsertModelProfileMutation();
  const deleteProfile = useDeleteModelProfileMutation();
  const reorderProfiles = useReorderModelProfilesMutation();
  const [scope, setScope] = useState<WritableScope>('global');
  const [search, setSearch] = useState('');
  const [profileEditor, setProfileEditor] = useState<ProfileEditorState | null>(null);
  const [profileOutcome, setProfileOutcome] = useState<'saved' | 'deleted' | null>(null);

  const data = inventory.data;
  const revision = scope === 'global' ? data?.globalRevision : data?.projectRevision;
  const writable =
    scope === 'global' ? data?.globalWritable === true : data?.projectWritable === true;
  const projectAvailable = data?.projectRevision !== null && data?.projectRevision !== undefined;
  const modelsRevision = data?.modelsRevision ?? null;
  const profiles = data?.managedProfiles ?? [];
  const globalModel = data?.models.find((model) => model.currentGlobal);
  const scopedModel =
    scope === 'project'
      ? (data?.models.find((model) => model.currentProject) ?? globalModel)
      : globalModel;
  const maxMapsToUltra = scopedModel?.maxMapsToUltra === true;
  const explicitThinkingLevel =
    scope === 'global' ? data?.globalThinkingLevel : data?.projectThinkingLevel;
  const selectedThinkingLevel =
    explicitThinkingLevel ?? data?.piContext.effectiveThinkingLevel ?? 'medium';
  const profileError = upsertProfile.error ?? deleteProfile.error ?? reorderProfiles.error;
  const profileErrorIsDelete = deleteProfile.isError;
  const query = search.trim().toLocaleLowerCase();
  const models = useMemo(() => {
    const matches = (data?.models ?? []).filter((model) => {
      if (!query) return true;
      return [model.provider, model.modelId, model.displayName, model.apiKind ?? ''].some((value) =>
        value.toLocaleLowerCase().includes(query),
      );
    });
    return matches.sort((left, right) => {
      if ((left.origin === 'builtIn') !== (right.origin === 'builtIn')) {
        return left.origin === 'builtIn' ? 1 : -1;
      }
      return (
        left.provider.localeCompare(right.provider) || left.modelId.localeCompare(right.modelId)
      );
    });
  }, [data?.models, query]);

  const refresh = () => {
    switchModel.reset();
    setThinkingLevel.reset();
    upsertProfile.reset();
    deleteProfile.reset();
    reorderProfiles.reset();
    setProfileOutcome(null);
    void Promise.all([refreshInventory(), bootstrap.refetch()]).catch(() => undefined);
  };

  const performSwitch = (provider: string, modelId: string) => {
    if (!revision || !writable) return;
    switchModel.mutate({ provider, modelId, scope, sourceRevision: revision });
  };

  const selectScope = (nextScope: WritableScope) => {
    switchModel.reset();
    setThinkingLevel.reset();
    setScope(nextScope);
  };

  const updateThinkingLevel = (level: ThinkingLevel) => {
    if (!revision || !writable) return;
    setThinkingLevel.mutate({ level, scope, sourceRevision: revision });
  };

  const openProfileEditor = (mode: ProfileEditorMode, profile: ModelProfileDto | null = null) => {
    upsertProfile.reset();
    deleteProfile.reset();
    setProfileOutcome(null);
    setProfileEditor({ mode, profile });
  };

  const saveProfile = (input: UpsertModelProfileInputDto) => {
    setProfileOutcome(null);
    upsertProfile.mutate(input, {
      onSuccess: () => {
        setProfileEditor(null);
        setProfileOutcome('saved');
      },
    });
  };

  const removeProfile = () => {
    if (!profileEditor?.profile || !modelsRevision) return;
    setProfileOutcome(null);
    deleteProfile.mutate(
      { profileId: profileEditor.profile.id, sourceRevision: modelsRevision },
      {
        onSuccess: () => {
          setProfileEditor(null);
          setProfileOutcome('deleted');
        },
      },
    );
  };

  const moveProfile = (index: number, direction: -1 | 1) => {
    const target = index + direction;
    if (target < 0 || target >= profiles.length) return;
    const profileIds = profiles.map((profile) => profile.id);
    const currentId = profileIds[index];
    const targetId = profileIds[target];
    if (!currentId || !targetId) return;
    profileIds[index] = targetId;
    profileIds[target] = currentId;
    reorderProfiles.mutate({ profileIds });
  };

  return (
    <div className="page-stack models-page">
      <PageHeader
        title={t('page.models')}
        actions={
          <div className="page-actions">
            <button
              type="button"
              className="button button-primary"
              disabled={!data?.profilesWritable || !modelsRevision}
              onClick={() => openProfileEditor('create')}
            >
              <Plus aria-hidden="true" size={16} />
              {t('models.profiles.add')}
            </button>
            <RefreshButton
              label={t('common.refresh')}
              pending={inventory.isFetching || bootstrap.isFetching}
              onClick={refresh}
            />
          </div>
        }
      />

      <section className="models-toolbar" aria-label={t('models.controls')}>
        <div className="segmented-control" role="group" aria-label={t('models.scope')}>
          <button
            type="button"
            className="segmented-control-item"
            aria-pressed={scope === 'global'}
            onClick={() => selectScope('global')}
          >
            {t('models.scopeGlobal')}
          </button>
          <button
            type="button"
            className="segmented-control-item"
            aria-pressed={scope === 'project'}
            disabled={!projectAvailable}
            onClick={() => selectScope('project')}
          >
            {t('models.scopeProject')}
          </button>
        </div>
        <div className="thinking-level-control">
          <label htmlFor="thinking-level-select">{t('models.thinkingLevel.label')}</label>
          <select
            id="thinking-level-select"
            aria-describedby="thinking-level-status"
            value={selectedThinkingLevel}
            disabled={!writable || !revision || setThinkingLevel.isPending}
            onChange={(event) => {
              const level = thinkingLevels.find(
                (candidate) => candidate === event.currentTarget.value,
              );
              if (level) updateThinkingLevel(level);
            }}
          >
            {thinkingLevels.map((level) => (
              <option value={level} key={level}>
                {level === 'max' && maxMapsToUltra
                  ? t('models.thinkingLevel.ultra')
                  : t(thinkingLevelKey(level))}
              </option>
            ))}
          </select>
          <small
            id="thinking-level-status"
            className={setThinkingLevel.isError ? 'thinking-level-error' : undefined}
            role={setThinkingLevel.isError ? 'alert' : 'status'}
          >
            {setThinkingLevel.isPending
              ? t('models.thinkingLevel.saving')
              : setThinkingLevel.isError
                ? t(thinkingErrorKey(setThinkingLevel.error))
                : setThinkingLevel.isSuccess
                  ? t('models.thinkingLevel.saved')
                  : explicitThinkingLevel === undefined || explicitThinkingLevel === null
                    ? scope === 'project'
                      ? t('models.thinkingLevel.inherited')
                      : t('models.thinkingLevel.default')
                    : t('models.thinkingLevel.configured')}
          </small>
        </div>
        <label className="model-search">
          <span className="visually-hidden">{t('models.search')}</span>
          <Search aria-hidden="true" size={16} />
          <input
            type="search"
            value={search}
            placeholder={t('models.search')}
            onChange={(event) => setSearch(event.target.value)}
          />
        </label>
        <div className="models-toolbar-status">
          <StatusBadge tone={writable ? 'healthy' : 'warning'}>
            {writable ? t('models.scopeWritable') : t('models.scopeReadOnly')}
          </StatusBadge>
          <span className="models-current-model">
            <span>{t('models.currentModel')}</span>
            <strong>{data?.piContext.effectiveModelLabel ?? t('common.unknown')}</strong>
          </span>
          <span>{t('models.count').replace('{count}', String(models.length))}</span>
          {switchModel.isSuccess ? (
            <span className="models-switch-status" role="status">
              <CheckCircle2 aria-hidden="true" size={14} />
              <span>{t('models.switchSucceeded')}</span>
            </span>
          ) : null}
        </div>
      </section>

      {inventory.isError ? (
        <StatePanel
          icon={AlertTriangle}
          title={t('error.title')}
          tone="danger"
          action={<RefreshButton label={t('common.retry')} onClick={refresh} />}
        />
      ) : null}
      {switchModel.isError ? (
        <StatePanel
          icon={AlertTriangle}
          title={t(mutationErrorKey(switchModel.error))}
          tone="danger"
          action={<RefreshButton label={t('common.refresh')} onClick={refresh} />}
        />
      ) : null}
      {profileError && !profileEditor ? (
        <StatePanel
          icon={AlertTriangle}
          title={t(profileErrorKey(profileError, profileErrorIsDelete))}
          tone="danger"
          action={<RefreshButton label={t('common.refresh')} onClick={refresh} />}
        />
      ) : null}
      {profileOutcome ? (
        <StatePanel
          icon={CheckCircle2}
          title={
            profileOutcome === 'saved' ? t('models.profiles.saved') : t('models.profiles.deleted')
          }
        />
      ) : null}
      {data && !data.credentialStoreAvailable ? (
        <StatePanel
          icon={LockKeyhole}
          title={t('models.profiles.secureStoreUnavailable')}
          tone="warning"
        />
      ) : null}
      {!writable && !inventory.isPending && !inventory.isError ? (
        <StatePanel
          icon={LockKeyhole}
          title={
            scope === 'project' && data?.piContext.trusted === false
              ? t('models.projectUntrusted')
              : t('models.scopeReadOnly')
          }
          tone="warning"
        />
      ) : null}

      {data?.diagnostics.map((diagnostic) => (
        <div
          className={`model-diagnostic model-diagnostic-${diagnostic.severity}`}
          key={`${diagnostic.code}-${diagnostic.message}`}
          role={diagnostic.severity === 'error' ? 'alert' : 'status'}
        >
          <AlertTriangle aria-hidden="true" size={16} />
          <span>{t(diagnosticKey(diagnostic))}</span>
        </div>
      ))}

      <section className="table-workspace" aria-label={t('page.models')}>
        <div className="data-table models-table" role="table">
          <div className="data-table-header" role="row">
            <span role="columnheader">{t('models.column.current')}</span>
            <span role="columnheader">{t('models.column.provider')}</span>
            <span role="columnheader">{t('models.column.api')}</span>
            <span role="columnheader">{t('models.column.capacity')}</span>
            <span role="columnheader">{t('models.column.credential')}</span>
            <span role="columnheader">{t('models.column.status')}</span>
            <span role="columnheader" className="model-actions-heading">
              {t('models.column.actions')}
            </span>
          </div>
          {inventory.isPending ? (
            <div className="data-table-empty" role="row">
              <CircleDashed aria-hidden="true" size={18} className="spin" />
              <span>{t('page.stateChecking')}</span>
            </div>
          ) : models.length === 0 ? (
            <div className="data-table-empty" role="row">
              <CircleDashed aria-hidden="true" size={18} />
              <span>{query ? t('models.noSearchResults') : t('page.stateUnavailable')}</span>
            </div>
          ) : (
            models.map((model) => {
              const isCurrent = scope === 'global' ? model.currentGlobal : model.currentProject;
              const credential = credentialPresentation(model.credentialState);
              const isPending =
                switchModel.isPending &&
                switchModel.variables?.provider === model.provider &&
                switchModel.variables.modelId === model.modelId;
              return (
                <div
                  className={isCurrent ? 'data-table-row data-table-row-current' : 'data-table-row'}
                  role="row"
                  key={model.stableId}
                >
                  <span
                    role="cell"
                    className="current-cell"
                    aria-label={isCurrent ? t('status.current') : t('models.notCurrent')}
                  >
                    {isCurrent ? <Check aria-hidden="true" size={16} /> : null}
                  </span>
                  <span role="cell" className="model-identity-cell">
                    <strong>{model.displayName}</strong>
                    <span>{model.provider}</span>
                    <code>{model.modelId}</code>
                  </span>
                  <span role="cell" className="model-detail-cell">
                    <span>{model.apiKind ?? t('common.unknown')}</span>
                    <small>{t(originKey(model.origin))}</small>
                  </span>
                  <span role="cell" className="model-capacity-cell">
                    <span>
                      {model.contextWindowLabel ?? t('common.unknown')} /{' '}
                      {model.maxOutputLabel ?? t('common.unknown')}
                    </span>
                    <small>
                      {model.thinking
                        ? model.maxMapsToUltra
                          ? t('models.thinkingUltra')
                          : t('models.thinking')
                        : t('models.standard')}
                    </small>
                  </span>
                  <span role="cell">
                    <StatusBadge tone={credential.tone}>{t(credential.key)}</StatusBadge>
                  </span>
                  <span role="cell">
                    <StatusBadge tone={model.available ? 'healthy' : 'warning'}>
                      {model.available ? t('status.available') : t('status.unavailable')}
                    </StatusBadge>
                  </span>
                  <span role="cell" className="model-actions-cell">
                    <button
                      type="button"
                      className="button button-secondary model-switch-button"
                      disabled={
                        isCurrent ||
                        !model.available ||
                        !writable ||
                        !revision ||
                        switchModel.isPending
                      }
                      onClick={() => performSwitch(model.provider, model.modelId)}
                    >
                      {isPending ? (
                        <CircleDashed aria-hidden="true" size={15} className="spin" />
                      ) : isCurrent ? (
                        <Check aria-hidden="true" size={15} />
                      ) : (
                        <ArrowRightLeft aria-hidden="true" size={15} />
                      )}
                      {isPending
                        ? t('models.switching')
                        : isCurrent
                          ? t('status.current')
                          : t('models.switch')}
                    </button>
                  </span>
                </div>
              );
            })
          )}
        </div>
      </section>

      <section className="managed-profiles-workspace" aria-labelledby="managed-profiles-title">
        <header className="workspace-section-header">
          <div>
            <h2 id="managed-profiles-title">{t('models.profiles.title')}</h2>
            <span>{t('models.profiles.count').replace('{count}', String(profiles.length))}</span>
          </div>
          <StatusBadge tone={data?.profilesWritable ? 'healthy' : 'warning'}>
            {data?.profilesWritable ? t('models.scopeWritable') : t('models.scopeReadOnly')}
          </StatusBadge>
        </header>
        {inventory.isPending ? (
          <div className="managed-profiles-empty">
            <CircleDashed aria-hidden="true" size={18} className="spin" />
            <span>{t('page.stateChecking')}</span>
          </div>
        ) : profiles.length === 0 ? (
          <div className="managed-profiles-empty">
            <ShieldCheck aria-hidden="true" size={18} />
            <span>{t('models.profiles.empty')}</span>
          </div>
        ) : (
          <div className="managed-profile-list">
            {profiles.map((profile, index) => (
              <div className="managed-profile-row" key={profile.id}>
                <div className="managed-profile-order">
                  <IconButton
                    icon={ArrowUp}
                    label={t('common.moveUp')}
                    size="small"
                    disabled={index === 0 || reorderProfiles.isPending}
                    onClick={() => moveProfile(index, -1)}
                  />
                  <IconButton
                    icon={ArrowDown}
                    label={t('common.moveDown')}
                    size="small"
                    disabled={index === profiles.length - 1 || reorderProfiles.isPending}
                    onClick={() => moveProfile(index, 1)}
                  />
                </div>
                <div className="managed-profile-identity">
                  <strong>{profile.displayName}</strong>
                  <span>
                    {profile.provider} / {profile.modelId}
                  </span>
                </div>
                <div className="managed-profile-endpoint">
                  <code>{profile.baseUrl ?? t('common.unknown')}</code>
                  <span>{profile.apiKind ?? t('common.unknown')}</span>
                </div>
                <div className="managed-profile-state">
                  <StatusBadge tone={profile.inSync ? 'healthy' : 'warning'}>
                    {profile.inSync ? t('models.profiles.managed') : t('models.profiles.outOfSync')}
                  </StatusBadge>
                  {profile.reasoning ? (
                    <span className="managed-profile-effort">
                      {profile.maxMapsToUltra
                        ? t('models.thinkingLevel.ultra')
                        : t('models.thinkingLevel.max')}
                    </span>
                  ) : null}
                </div>
                <div className="managed-profile-actions">
                  <IconButton
                    icon={Copy}
                    label={t('common.duplicate')}
                    size="small"
                    disabled={!profile.inSync || !data?.profilesWritable}
                    onClick={() => openProfileEditor('duplicate', profile)}
                  />
                  <IconButton
                    icon={Pencil}
                    label={t('common.edit')}
                    size="small"
                    disabled={!profile.inSync || !data?.profilesWritable}
                    onClick={() => openProfileEditor('edit', profile)}
                  />
                </div>
              </div>
            ))}
          </div>
        )}
      </section>

      {profileEditor && modelsRevision ? (
        <ModelProfileSheet
          key={`${profileEditor.mode}-${profileEditor.profile?.id ?? 'new'}`}
          mode={profileEditor.mode}
          profile={profileEditor.profile}
          sourceRevision={modelsRevision}
          pending={upsertProfile.isPending}
          deleting={deleteProfile.isPending}
          serverField={
            upsertProfile.error instanceof AppCommandError ? upsertProfile.error.field : null
          }
          errorMessage={
            upsertProfile.error
              ? t(profileErrorKey(upsertProfile.error, false))
              : deleteProfile.error
                ? t(profileErrorKey(deleteProfile.error, true))
                : null
          }
          onClose={() => setProfileEditor(null)}
          onSubmit={saveProfile}
          onDelete={profileEditor.mode === 'edit' ? removeProfile : null}
        />
      ) : null}
    </div>
  );
}
