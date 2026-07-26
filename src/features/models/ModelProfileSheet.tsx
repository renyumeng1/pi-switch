import { Save, Trash2, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import { useForm } from 'react-hook-form';
import type { ReactNode } from 'react';

import type {
  ModelApiKind,
  ModelProfileDto,
  UpsertModelProfileInputDto,
} from '../../bindings/generated';
import { IconButton } from '../../components/IconButton';
import { useLocale } from '../../lib/i18n/LocaleContext';

export type ProfileEditorMode = 'create' | 'edit' | 'duplicate';

interface ModelProfileSheetProps {
  mode: ProfileEditorMode;
  profile: ModelProfileDto | null;
  sourceRevision: string;
  pending: boolean;
  deleting: boolean;
  serverField: string | null;
  errorMessage: string | null;
  onClose: () => void;
  onSubmit: (input: UpsertModelProfileInputDto) => void;
  onDelete: (() => void) | null;
}

interface ProfileFormValues {
  provider: string;
  modelId: string;
  displayName: string;
  baseUrl: string;
  apiKind: ModelApiKind;
  credential: string;
  authHeader: boolean;
  reasoning: boolean;
  images: boolean;
  maxMapsToUltra: boolean;
  contextWindow: number;
  maxTokens: number;
}

const apiKinds: ModelApiKind[] = [
  'openai-responses',
  'openai-completions',
  'anthropic-messages',
  'google-generative-ai',
];

export function ModelProfileSheet({
  mode,
  profile,
  sourceRevision,
  pending,
  deleting,
  serverField,
  errorMessage,
  onClose,
  onSubmit,
  onDelete,
}: ModelProfileSheetProps) {
  const { t } = useLocale();
  const dialogRef = useRef<HTMLDialogElement>(null);
  const [confirmDelete, setConfirmDelete] = useState(false);
  const editing = mode === 'edit';
  const defaults = formDefaults(mode, profile);
  const {
    register,
    handleSubmit,
    getValues,
    setFocus,
    watch,
    formState: { errors },
  } = useForm<ProfileFormValues>({ defaultValues: defaults });
  const reasoningEnabled = watch('reasoning');

  useEffect(() => {
    const dialog = dialogRef.current;
    if (!dialog) return;
    if (typeof dialog.showModal === 'function') dialog.showModal();
    else dialog.setAttribute('open', '');
    setFocus('provider');
    return () => {
      if (dialog.open && typeof dialog.close === 'function') dialog.close();
    };
  }, [setFocus]);

  const title =
    mode === 'edit'
      ? t('models.profiles.editTitle')
      : mode === 'duplicate'
        ? t('models.profiles.duplicateTitle')
        : t('models.profiles.createTitle');
  const fieldMessage = (field: keyof ProfileFormValues) => {
    if (errors[field]?.type === 'required') return t('models.profiles.fieldRequired');
    if (errors[field] || serverField === field) return t('models.profiles.fieldInvalid');
    return null;
  };

  return (
    <dialog
      ref={dialogRef}
      className="profile-dialog"
      aria-labelledby="profile-dialog-title"
      onCancel={(event) => {
        event.preventDefault();
        if (!pending && !deleting) onClose();
      }}
    >
      <div className="profile-sheet">
        <header className="profile-sheet-header">
          <h2 id="profile-dialog-title">{title}</h2>
          <IconButton
            icon={X}
            label={t('common.close')}
            onClick={onClose}
            disabled={pending || deleting}
          />
        </header>

        <form
          className="profile-form"
          onSubmit={(event) => void handleSubmit(onSubmitValues)(event)}
        >
          {errorMessage ? (
            <div className="profile-form-error" role="alert">
              {errorMessage}
            </div>
          ) : null}
          <div className="profile-form-grid">
            <FormField label={t('models.profiles.provider')} message={fieldMessage('provider')}>
              <input
                readOnly={editing}
                aria-invalid={Boolean(fieldMessage('provider'))}
                {...register('provider', {
                  required: true,
                  maxLength: 64,
                  pattern: /^[A-Za-z0-9._-]+$/,
                })}
              />
            </FormField>
            <FormField label={t('models.profiles.modelId')} message={fieldMessage('modelId')}>
              <input
                readOnly={editing}
                aria-invalid={Boolean(fieldMessage('modelId'))}
                {...register('modelId', {
                  required: true,
                  maxLength: 256,
                  pattern: /^[A-Za-z0-9._:/-]+$/,
                })}
              />
            </FormField>
            <FormField
              label={t('models.profiles.displayName')}
              message={fieldMessage('displayName')}
            >
              <input
                aria-invalid={Boolean(fieldMessage('displayName'))}
                {...register('displayName', { required: true, maxLength: 128 })}
              />
            </FormField>
            <FormField label={t('models.profiles.apiKind')} message={fieldMessage('apiKind')}>
              <select {...register('apiKind', { required: true })}>
                {apiKinds.map((api) => (
                  <option value={api} key={api}>
                    {api}
                  </option>
                ))}
              </select>
            </FormField>
          </div>

          <FormField label={t('models.profiles.baseUrl')} message={fieldMessage('baseUrl')}>
            <input
              type="url"
              inputMode="url"
              aria-invalid={Boolean(fieldMessage('baseUrl'))}
              {...register('baseUrl', {
                required: true,
                validate: validBaseUrl,
              })}
            />
          </FormField>

          <FormField
            label={editing ? t('models.profiles.credentialKeep') : t('models.profiles.credential')}
            message={fieldMessage('credential')}
          >
            <input
              type="password"
              autoComplete="new-password"
              aria-invalid={Boolean(fieldMessage('credential'))}
              {...register('credential', {
                required: editing ? false : true,
                maxLength: 32768,
              })}
            />
          </FormField>

          <div className="profile-form-grid profile-number-grid">
            <FormField
              label={t('models.profiles.contextWindow')}
              message={fieldMessage('contextWindow')}
            >
              <input
                type="number"
                min={1}
                max={10_000_000}
                step={1}
                {...register('contextWindow', {
                  required: true,
                  valueAsNumber: true,
                  min: 1,
                  max: 10_000_000,
                })}
              />
            </FormField>
            <FormField label={t('models.profiles.maxTokens')} message={fieldMessage('maxTokens')}>
              <input
                type="number"
                min={1}
                max={10_000_000}
                step={1}
                {...register('maxTokens', {
                  required: true,
                  valueAsNumber: true,
                  min: 1,
                  validate: (value) => value <= getValues('contextWindow'),
                })}
              />
            </FormField>
          </div>

          <div className="profile-toggle-grid">
            <label className="check-control">
              <input type="checkbox" {...register('authHeader')} />
              <span>{t('models.profiles.authHeader')}</span>
            </label>
            <label className="check-control">
              <input type="checkbox" {...register('reasoning')} />
              <span>{t('models.profiles.reasoning')}</span>
            </label>
            <label className="check-control">
              <input type="checkbox" {...register('images')} />
              <span>{t('models.profiles.images')}</span>
            </label>
            <label className="check-control">
              <input type="checkbox" disabled={!reasoningEnabled} {...register('maxMapsToUltra')} />
              <span>{t('models.profiles.maxMapsToUltra')}</span>
            </label>
          </div>

          {editing && onDelete ? (
            <div className="profile-delete-zone">
              {confirmDelete ? (
                <div className="profile-delete-confirm" role="alert">
                  <strong>{t('models.profiles.deleteTitle')}</strong>
                  <span>{t('models.profiles.deleteConfirm')}</span>
                  <div className="profile-delete-actions">
                    <button
                      type="button"
                      className="button button-ghost"
                      onClick={() => setConfirmDelete(false)}
                      disabled={deleting}
                    >
                      {t('common.cancel')}
                    </button>
                    <button
                      type="button"
                      className="button button-danger"
                      onClick={onDelete}
                      disabled={deleting}
                    >
                      <Trash2 aria-hidden="true" size={16} />
                      {t('common.delete')}
                    </button>
                  </div>
                </div>
              ) : (
                <button
                  type="button"
                  className="button button-ghost danger-text"
                  onClick={() => setConfirmDelete(true)}
                >
                  <Trash2 aria-hidden="true" size={16} />
                  {t('common.delete')}
                </button>
              )}
            </div>
          ) : null}

          <footer className="profile-sheet-footer">
            <button
              type="button"
              className="button button-ghost"
              onClick={onClose}
              disabled={pending || deleting}
            >
              {t('common.cancel')}
            </button>
            <button type="submit" className="button button-primary" disabled={pending || deleting}>
              <Save aria-hidden="true" size={16} />
              {t('common.save')}
            </button>
          </footer>
        </form>
      </div>
    </dialog>
  );

  function onSubmitValues(values: ProfileFormValues) {
    onSubmit({
      profileId: editing ? (profile?.id ?? null) : null,
      provider: values.provider,
      modelId: values.modelId,
      displayName: values.displayName,
      baseUrl: values.baseUrl,
      apiKind: values.apiKind,
      authHeader: values.authHeader,
      reasoning: values.reasoning,
      images: values.images,
      maxMapsToUltra: values.reasoning && values.maxMapsToUltra,
      contextWindow: values.contextWindow,
      maxTokens: values.maxTokens,
      credential: values.credential === '' ? null : values.credential,
      sourceRevision,
    });
  }
}

interface FormFieldProps {
  label: string;
  message: string | null;
  children: ReactNode;
}

function FormField({ label, message, children }: FormFieldProps) {
  return (
    <label className="form-field">
      <span>{label}</span>
      {children}
      {message ? <small className="form-field-error">{message}</small> : null}
    </label>
  );
}

function formDefaults(mode: ProfileEditorMode, profile: ModelProfileDto | null): ProfileFormValues {
  const duplicate = mode === 'duplicate';
  return {
    provider: profile ? `${profile.provider}${duplicate ? '-copy' : ''}` : '',
    modelId: profile?.modelId ?? '',
    displayName: profile?.displayName ?? '',
    baseUrl: profile?.baseUrl ?? 'https://',
    apiKind: profile?.apiKind ?? 'openai-responses',
    credential: '',
    authHeader: profile?.authHeader ?? true,
    reasoning: profile?.reasoning ?? false,
    images: profile?.images ?? false,
    maxMapsToUltra: profile?.maxMapsToUltra ?? false,
    contextWindow: profile?.contextWindow ?? 128000,
    maxTokens: profile?.maxTokens ?? 16384,
  };
}

function validBaseUrl(value: string) {
  try {
    const url = new URL(value);
    return (
      (url.protocol === 'http:' || url.protocol === 'https:') &&
      Boolean(url.hostname) &&
      !url.username &&
      !url.password &&
      !url.search &&
      !url.hash
    );
  } catch {
    return false;
  }
}
