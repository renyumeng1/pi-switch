mod document;

use std::{
    collections::{BTreeMap, HashMap},
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, PoisonError},
    time::{Duration, Instant},
};

use serde_json::Value;
use thiserror::Error;
use url::Url;
use uuid::Uuid;

use crate::{
    contracts::{
        CredentialState, DeleteModelProfileInputDto, DiagnosticDto, DiagnosticSeverity,
        ModelApiKind, ModelInventoryDto, ModelOptionDto, ModelOrigin, ModelProfileDto,
        PiContextDto, PiDetection, Scope, SetThinkingLevelInputDto, SwitchModelInputDto,
        ThinkingLevel, UpsertModelProfileInputDto,
    },
    infrastructure::{
        platform::{AtomicFilePort, ExecutableCandidate, ExecutableLocatorPort, PlatformError},
        process::{ProcessError, ProcessRequest, ProcessRunnerPort},
    },
};

use self::document::{
    ConfigDocumentError, ModelProfileDocumentInput, ParsedDocument,
    delete_model_profile as delete_profile_document, edit_model_defaults, edit_thinking_level,
    sha256, upsert_model_profile as upsert_profile_document,
};

const SUPPORTED_PI_VERSION_PREFIX: &str = "0.82.";
const PROCESS_CACHE_TTL: Duration = Duration::from_secs(60);
const SUPPORTED_APIS: &[&str] = &[
    "openai-completions",
    "openai-responses",
    "anthropic-messages",
    "google-generative-ai",
];

#[derive(Debug, Error)]
pub enum PiRuntimeError {
    #[error("platform capability failed")]
    Platform(#[from] PlatformError),
    #[error("Pi process execution failed")]
    Process(#[from] ProcessError),
    #[error("Pi configuration is invalid")]
    Config(#[from] ConfigDocumentError),
    #[error("configuration source changed outside Pi Switch")]
    ExternalChange,
    #[error("the requested model is not available")]
    ModelUnavailable,
    #[error("the requested scope is not writable")]
    ScopeReadOnly,
    #[error("a previous configuration operation requires recovery")]
    RecoveryRequired,
    #[error("the configuration replacement could not be verified")]
    VerificationFailed,
    #[error("managed profile input is invalid")]
    ProfileInvalid { field: &'static str },
    #[error("a provider with this identity already exists")]
    ProfileConflict,
    #[error("the managed profile no longer matches its Pi configuration")]
    ProfileOutOfSync,
    #[error("the managed profile is currently selected")]
    ProfileActive,
    #[error("the managed profile does not exist")]
    ProfileMissing,
    #[error("the credential broker is unavailable")]
    SecretBrokerUnavailable,
}

impl PiRuntimeError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Platform(_) => "platform.operation_failed",
            Self::Process(_) => "pi.process_failed",
            Self::Config(_) => "pi.config_invalid",
            Self::ExternalChange => "config.external_change",
            Self::ModelUnavailable => "model.unavailable",
            Self::ScopeReadOnly => "config.scope_read_only",
            Self::RecoveryRequired => "config.recovery_required",
            Self::VerificationFailed => "config.verification_failed",
            Self::ProfileInvalid { .. } => "profile.invalid",
            Self::ProfileConflict => "profile.conflict",
            Self::ProfileOutOfSync => "profile.out_of_sync",
            Self::ProfileActive => "profile.active",
            Self::ProfileMissing => "profile.missing",
            Self::SecretBrokerUnavailable => "profile.secret_broker_unavailable",
        }
    }

    #[must_use]
    pub const fn safe_message(&self) -> &'static str {
        match self {
            Self::Platform(_) => "The desktop operation could not be completed.",
            Self::Process(_) => "Pi could not be inspected safely.",
            Self::Config(_) => "The Pi configuration is invalid and was not changed.",
            Self::ExternalChange => "The Pi configuration changed. Reload it before trying again.",
            Self::ModelUnavailable => "The selected model is not available to Pi.",
            Self::ScopeReadOnly => "The selected configuration scope is read-only.",
            Self::RecoveryRequired => {
                "Resolve the unfinished configuration operation before making another change."
            }
            Self::VerificationFailed => {
                "Pi did not confirm the selected model. The previous configuration was restored."
            }
            Self::ProfileInvalid { .. } => "Check the highlighted profile field and try again.",
            Self::ProfileConflict => "That provider or model is already configured in Pi.",
            Self::ProfileOutOfSync => {
                "This managed profile changed outside Pi Switch. Reload before editing it."
            }
            Self::ProfileActive => "Switch away from this profile before deleting it.",
            Self::ProfileMissing => "This managed profile no longer exists.",
            Self::SecretBrokerUnavailable => {
                "The secure credential broker is unavailable in this desktop build."
            }
        }
    }

    #[must_use]
    pub const fn retryable(&self) -> bool {
        matches!(
            self,
            Self::Platform(_) | Self::Process(_) | Self::ExternalChange | Self::VerificationFailed
        )
    }

    #[must_use]
    pub const fn field(&self) -> Option<&'static str> {
        match self {
            Self::ProfileInvalid { field } => Some(field),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct PiRuntimeService {
    working_dir: PathBuf,
    agent_dir: PathBuf,
    backups_dir: PathBuf,
    files: Arc<dyn AtomicFilePort>,
    executables: Arc<dyn ExecutableLocatorPort>,
    process: Arc<dyn ProcessRunnerPort>,
    secret_helper: PathBuf,
    caches: Arc<RuntimeCaches>,
}

type ModelListCacheKey = (PathBuf, Vec<OsString>, Option<String>);

struct CachedModelList {
    cached_at: Instant,
    key: ModelListCacheKey,
    models: Option<Vec<ListedModel>>,
}

#[derive(Default)]
struct RuntimeCaches {
    installation: Mutex<Option<(Instant, PiInstallation)>>,
    model_list: Mutex<Option<CachedModelList>>,
}

#[derive(Debug, Clone)]
pub struct ManagedProfileIdentity {
    pub id: String,
    pub provider: String,
    pub model_id: String,
    pub secret_ref_id: String,
    pub sort_order: u32,
    pub secret_present: bool,
}

pub struct PreparedSettingsMutation {
    pub id: String,
    pub scope: Scope,
    pub target_path: PathBuf,
    pub backup_path: PathBuf,
    pub old_revision: String,
    pub new_revision: String,
    old_bytes: Vec<u8>,
    new_bytes: Vec<u8>,
}

pub struct PreparedModelSwitch {
    pub settings: PreparedSettingsMutation,
    pub provider: String,
    pub model_id: String,
}

pub struct PreparedThinkingLevelUpdate {
    pub settings: PreparedSettingsMutation,
    pub level: ThinkingLevel,
}

#[derive(Debug)]
pub struct CommitFailure {
    pub error: PiRuntimeError,
    pub recovery_required: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileMutationKind {
    Upsert,
    Delete,
}

pub struct PreparedProfileMutation {
    pub id: String,
    pub kind: ProfileMutationKind,
    pub profile_id: String,
    pub provider: String,
    pub model_id: String,
    pub secret_ref_id: String,
    pub target_path: PathBuf,
    pub backup_path: PathBuf,
    pub old_revision: String,
    pub new_revision: String,
    old_bytes: Vec<u8>,
    new_bytes: Vec<u8>,
}

#[derive(Clone)]
struct PiInstallation {
    detection: PiDetection,
    version: Option<String>,
    command: Option<ExecutableCandidate>,
    diagnostics: Vec<DiagnosticDto>,
}

struct SourceObservation {
    document: Option<ParsedDocument>,
    diagnostics: Vec<DiagnosticDto>,
}

#[derive(Clone)]
struct ListedModel {
    provider: String,
    model_id: String,
    context_window_label: String,
    max_output_label: String,
    thinking: bool,
    images: bool,
}

#[derive(Clone)]
struct CustomModel {
    provider: String,
    model_id: String,
    display_name: String,
    api_kind: Option<String>,
    credential_state: CredentialState,
    max_maps_to_ultra: bool,
}

impl PiRuntimeService {
    #[must_use]
    pub fn new(
        working_dir: PathBuf,
        backups_dir: PathBuf,
        files: Arc<dyn AtomicFilePort>,
        executables: Arc<dyn ExecutableLocatorPort>,
        process: Arc<dyn ProcessRunnerPort>,
    ) -> Self {
        let agent_dir = resolve_agent_dir(&working_dir);
        let secret_helper = resolve_secret_helper_path();
        Self::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            files,
            executables,
            process,
            secret_helper,
        )
    }

    fn with_agent_dir(
        working_dir: PathBuf,
        agent_dir: PathBuf,
        backups_dir: PathBuf,
        files: Arc<dyn AtomicFilePort>,
        executables: Arc<dyn ExecutableLocatorPort>,
        process: Arc<dyn ProcessRunnerPort>,
        secret_helper: PathBuf,
    ) -> Self {
        Self {
            working_dir,
            agent_dir,
            backups_dir,
            files,
            executables,
            process,
            secret_helper,
            caches: Arc::new(RuntimeCaches::default()),
        }
    }

    /// Observe Pi and reduce its effective model state into a renderer-safe inventory.
    ///
    /// # Errors
    ///
    /// Returns a runtime error only when the platform boundary itself cannot be used.
    pub fn model_inventory(&self) -> Result<ModelInventoryDto, PiRuntimeError> {
        let installation = self.discover_installation_cached()?;
        let global_path = self.agent_dir.join("settings.json");
        let models_path = self.agent_dir.join("models.json");
        let global = self.observe_source(&global_path, "pi.global_settings");
        let models = self.observe_source(&models_path, "pi.models");
        let models_revision = source_revision(&models);
        let project_path = self.working_dir.join(".pi").join("settings.json");
        let project = self.observe_source(&project_path, "pi.project_settings");
        let trust = self.resolve_project_trust(&self.agent_dir, &global, &project);

        let global_defaults = defaults_from_source(&global);
        let project_defaults = if trust {
            defaults_from_source(&project)
        } else {
            (None, None)
        };
        let (global_thinking_level, project_thinking_level, effective_thinking_level) =
            scoped_thinking_levels(&global, &project, trust);
        let effective_provider = project_defaults
            .0
            .clone()
            .or_else(|| global_defaults.0.clone());
        let effective_model = project_defaults
            .1
            .clone()
            .or_else(|| global_defaults.1.clone());
        let effective_scope = if project_defaults.0.is_some() && project_defaults.1.is_some() {
            Scope::Project
        } else if global_defaults.0.is_some() && global_defaults.1.is_some() {
            Scope::Global
        } else {
            Scope::Unavailable
        };

        let writable_version = installation
            .version
            .as_deref()
            .is_some_and(|version| version.starts_with(SUPPORTED_PI_VERSION_PREFIX));
        let pi_available = installation.detection == PiDetection::Available;
        let global_writable = pi_available && writable_version && global.document.is_some();
        let project_writable = global_writable && trust && project.document.is_some();
        let credential_store_available = self.secret_helper_available();
        let profiles_writable = pi_available
            && writable_version
            && models.document.is_some()
            && credential_store_available;

        let mut diagnostics =
            inventory_diagnostics(&installation, &global, &models, &project, trust);

        let listed = if let Some(command) = &installation.command {
            self.list_models_or_diagnose(command, models_revision.as_deref(), &mut diagnostics)
        } else {
            Vec::new()
        };
        let custom = custom_models(&models, &mut diagnostics);
        let model_options = merge_models(
            listed,
            custom,
            &global_defaults,
            &project_defaults,
            effective_provider.as_deref(),
            effective_model.as_deref(),
        );

        let project_selected = project.document.is_some();
        let pi_context = PiContextDto {
            detection: installation.detection,
            version: installation.version,
            project_label: project_selected.then(|| project_label(&self.working_dir)),
            project_path_label: project_selected
                .then(|| self.working_dir.to_string_lossy().into_owned()),
            trusted: project_selected.then_some(trust),
            effective_model_label: effective_provider
                .zip(effective_model)
                .map(|(provider, model)| format!("{provider} / {model}")),
            effective_thinking_level,
            scope: if pi_available {
                effective_scope
            } else {
                Scope::Unavailable
            },
        };

        Ok(ModelInventoryDto {
            pi_context,
            global_revision: source_revision(&global),
            project_revision: source_revision(&project),
            global_thinking_level,
            project_thinking_level,
            global_writable,
            project_writable,
            models_revision,
            profiles_writable,
            credential_store_available,
            models: model_options,
            managed_profiles: Vec::new(),
            diagnostics,
        })
    }

    /// Drop cached Pi process results so the next observation re-probes the CLI.
    pub fn invalidate_process_cache(&self) {
        *self
            .caches
            .installation
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
        *self
            .caches
            .model_list
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Validate and prepare a recoverable model switch without touching the live file.
    ///
    /// # Errors
    ///
    /// Returns a runtime error for an unavailable model, read-only scope, stale
    /// revision, invalid source document, or backup failure.
    pub fn prepare_model_switch(
        &self,
        input: &SwitchModelInputDto,
    ) -> Result<PreparedModelSwitch, PiRuntimeError> {
        let inventory = self.model_inventory()?;
        let selected = inventory.models.iter().find(|model| {
            model.provider == input.provider && model.model_id == input.model_id && model.available
        });
        if selected.is_none() {
            return Err(PiRuntimeError::ModelUnavailable);
        }

        let settings = self.prepare_settings_mutation(
            &inventory,
            input.scope,
            &input.source_revision,
            |old_bytes| edit_model_defaults(old_bytes, &input.provider, &input.model_id),
        )?;

        Ok(PreparedModelSwitch {
            settings,
            provider: input.provider.clone(),
            model_id: input.model_id.clone(),
        })
    }

    /// Commit a prepared model switch, verify Pi state, and roll back on failure.
    ///
    /// # Errors
    ///
    /// Returns a commit failure indicating whether startup recovery must block writes.
    pub fn commit_model_switch(
        &self,
        prepared: &PreparedModelSwitch,
    ) -> Result<ModelInventoryDto, CommitFailure> {
        self.commit_settings_mutation(&prepared.settings, || self.verify_prepared_switch(prepared))
    }

    /// Validate and prepare a recoverable scoped thinking-level update.
    ///
    /// # Errors
    ///
    /// Returns a runtime error for a read-only scope, stale revision, invalid
    /// source document, or backup failure.
    pub fn prepare_thinking_level_update(
        &self,
        input: &SetThinkingLevelInputDto,
    ) -> Result<PreparedThinkingLevelUpdate, PiRuntimeError> {
        let inventory = self.model_inventory()?;
        let settings = self.prepare_settings_mutation(
            &inventory,
            input.scope,
            &input.source_revision,
            |old_bytes| edit_thinking_level(old_bytes, input.level.as_pi_value()),
        )?;
        Ok(PreparedThinkingLevelUpdate {
            settings,
            level: input.level,
        })
    }

    /// Commit a prepared thinking-level update and verify the selected scope.
    ///
    /// # Errors
    ///
    /// Returns a commit failure indicating whether rollback itself failed.
    pub fn commit_thinking_level_update(
        &self,
        prepared: &PreparedThinkingLevelUpdate,
    ) -> Result<ModelInventoryDto, CommitFailure> {
        self.commit_settings_mutation(&prepared.settings, || {
            self.verify_prepared_thinking_level(prepared)
        })
    }

    fn prepare_settings_mutation<F>(
        &self,
        inventory: &ModelInventoryDto,
        scope: Scope,
        source_revision: &str,
        edit: F,
    ) -> Result<PreparedSettingsMutation, PiRuntimeError>
    where
        F: FnOnce(&[u8]) -> Result<Vec<u8>, ConfigDocumentError>,
    {
        let (target_path, expected_revision, writable, scope_label) = match scope {
            Scope::Global => (
                self.agent_dir.join("settings.json"),
                inventory.global_revision.as_deref(),
                inventory.global_writable,
                "global",
            ),
            Scope::Project => (
                self.working_dir.join(".pi").join("settings.json"),
                inventory.project_revision.as_deref(),
                inventory.project_writable,
                "project",
            ),
            Scope::Unavailable => return Err(PiRuntimeError::ScopeReadOnly),
        };
        if !writable {
            return Err(PiRuntimeError::ScopeReadOnly);
        }
        if expected_revision != Some(source_revision) {
            return Err(PiRuntimeError::ExternalChange);
        }

        let old_bytes = self
            .files
            .read(target_path.clone())?
            .ok_or(PiRuntimeError::ScopeReadOnly)?;
        let old_revision = sha256(&old_bytes);
        if old_revision != source_revision {
            return Err(PiRuntimeError::ExternalChange);
        }
        let new_bytes = edit(&old_bytes)?;
        let new_revision = sha256(&new_bytes);
        let id = Uuid::new_v4().to_string();
        let backup_path = self
            .backups_dir
            .join("config")
            .join(format!("{id}-{scope_label}-settings.json"));
        self.files
            .write_new(backup_path.clone(), old_bytes.clone())?;

        Ok(PreparedSettingsMutation {
            id,
            scope,
            target_path,
            backup_path,
            old_revision,
            new_revision,
            old_bytes,
            new_bytes,
        })
    }

    fn commit_settings_mutation<T, F>(
        &self,
        prepared: &PreparedSettingsMutation,
        verify: F,
    ) -> Result<T, CommitFailure>
    where
        F: FnOnce() -> Result<T, PiRuntimeError>,
    {
        let current = self
            .files
            .read(prepared.target_path.clone())
            .map_err(|error| CommitFailure {
                error: PiRuntimeError::Platform(error),
                recovery_required: false,
            })?;
        let Some(current) = current else {
            return Err(CommitFailure {
                error: PiRuntimeError::ExternalChange,
                recovery_required: false,
            });
        };
        if sha256(&current) != prepared.old_revision {
            return Err(CommitFailure {
                error: PiRuntimeError::ExternalChange,
                recovery_required: false,
            });
        }

        if let Err(error) = self
            .files
            .replace(prepared.target_path.clone(), prepared.new_bytes.clone())
        {
            return Err(CommitFailure {
                error: PiRuntimeError::Platform(error),
                recovery_required: false,
            });
        }

        match verify() {
            Ok(result) => Ok(result),
            Err(error) => Err(CommitFailure {
                error,
                recovery_required: self.rollback_settings_mutation(prepared).is_err(),
            }),
        }
    }

    fn rollback_settings_mutation(
        &self,
        prepared: &PreparedSettingsMutation,
    ) -> Result<(), PiRuntimeError> {
        self.files
            .replace(prepared.target_path.clone(), prepared.old_bytes.clone())?;
        let restored = self.files.read(prepared.target_path.clone())?;
        if restored
            .as_deref()
            .is_some_and(|bytes| sha256(bytes) == prepared.old_revision)
        {
            Ok(())
        } else {
            Err(PiRuntimeError::VerificationFailed)
        }
    }

    #[must_use]
    pub fn secret_helper_available(&self) -> bool {
        cfg!(any(target_os = "windows", target_os = "macos")) && self.secret_helper.is_file()
    }

    /// Project one Pi Switch-owned profile without exposing its credential value.
    ///
    /// # Errors
    ///
    /// Returns a runtime error when `models.json` cannot be read or parsed safely.
    pub fn model_profile(
        &self,
        identity: &ManagedProfileIdentity,
    ) -> Result<ModelProfileDto, PiRuntimeError> {
        let models_path = self.agent_dir.join("models.json");
        let bytes = self
            .files
            .read(models_path)?
            .ok_or(PiRuntimeError::ProfileMissing)?;
        let document = ParsedDocument::parse(&bytes)?;
        let expected_command = self.secret_command(&identity.secret_ref_id);
        Ok(profile_dto_from_value(
            &document.value,
            identity,
            &expected_command,
        ))
    }

    /// Prepare a managed profile create/update without changing live Pi state.
    ///
    /// # Errors
    ///
    /// Returns a runtime error for invalid input, stale source state, ownership
    /// drift, conflicts, or a missing credential broker.
    pub fn prepare_profile_upsert(
        &self,
        existing: Option<&ManagedProfileIdentity>,
        target: &ManagedProfileIdentity,
        input: &UpsertModelProfileInputDto,
    ) -> Result<PreparedProfileMutation, PiRuntimeError> {
        validate_profile_input(input, existing.is_some())?;
        if !self.secret_helper_available() {
            return Err(PiRuntimeError::SecretBrokerUnavailable);
        }
        if let Some(existing) = existing {
            if existing.provider != input.provider || existing.model_id != input.model_id {
                return Err(PiRuntimeError::ProfileInvalid { field: "provider" });
            }
            if !self.model_profile(existing)?.in_sync {
                return Err(PiRuntimeError::ProfileOutOfSync);
            }
        }

        let inventory = self.model_inventory()?;
        if !inventory.profiles_writable {
            return Err(PiRuntimeError::ScopeReadOnly);
        }
        if inventory.models_revision.as_deref() != Some(input.source_revision.as_str()) {
            return Err(PiRuntimeError::ExternalChange);
        }

        let target_path = self.agent_dir.join("models.json");
        let old_bytes = self
            .files
            .read(target_path.clone())?
            .ok_or(PiRuntimeError::ScopeReadOnly)?;
        let old_revision = sha256(&old_bytes);
        if old_revision != input.source_revision {
            return Err(PiRuntimeError::ExternalChange);
        }
        let document = ParsedDocument::parse(&old_bytes)?;
        if existing.is_none() && provider_exists(&document.value, &input.provider) {
            return Err(PiRuntimeError::ProfileConflict);
        }

        let api_key_command = self.secret_command(&target.secret_ref_id);
        let new_bytes = upsert_profile_document(
            &old_bytes,
            &ModelProfileDocumentInput {
                provider: &input.provider,
                model_id: &input.model_id,
                display_name: input.display_name.trim(),
                base_url: input.base_url.trim(),
                api_kind: input.api_kind.as_pi_value(),
                api_key_command: &api_key_command,
                auth_header: input.auth_header,
                reasoning: input.reasoning,
                images: input.images,
                max_maps_to_ultra: input.max_maps_to_ultra,
                context_window: input.context_window,
                max_tokens: input.max_tokens,
            },
            existing.is_some(),
        )?;
        self.prepare_profile_mutation(
            ProfileMutationKind::Upsert,
            target,
            target_path,
            old_bytes,
            new_bytes,
        )
    }

    /// Prepare deletion of an owned, inactive profile without changing Pi state.
    ///
    /// # Errors
    ///
    /// Returns a runtime error when the profile is stale, active, or no longer owned.
    pub fn prepare_profile_delete(
        &self,
        identity: &ManagedProfileIdentity,
        input: &DeleteModelProfileInputDto,
    ) -> Result<PreparedProfileMutation, PiRuntimeError> {
        if input.profile_id != identity.id {
            return Err(PiRuntimeError::ProfileMissing);
        }
        let inventory = self.model_inventory()?;
        if inventory.models_revision.as_deref() != Some(input.source_revision.as_str()) {
            return Err(PiRuntimeError::ExternalChange);
        }
        if inventory.models.iter().any(|model| {
            model.provider == identity.provider
                && model.model_id == identity.model_id
                && (model.current_global || model.current_project)
        }) {
            return Err(PiRuntimeError::ProfileActive);
        }
        if !self.model_profile(identity)?.in_sync {
            return Err(PiRuntimeError::ProfileOutOfSync);
        }

        let target_path = self.agent_dir.join("models.json");
        let old_bytes = self
            .files
            .read(target_path.clone())?
            .ok_or(PiRuntimeError::ScopeReadOnly)?;
        let old_revision = sha256(&old_bytes);
        if old_revision != input.source_revision {
            return Err(PiRuntimeError::ExternalChange);
        }
        let new_bytes = delete_profile_document(&old_bytes, &identity.provider)?;
        self.prepare_profile_mutation(
            ProfileMutationKind::Delete,
            identity,
            target_path,
            old_bytes,
            new_bytes,
        )
    }

    /// Commit and verify a prepared profile mutation, rolling back on failure.
    ///
    /// # Errors
    ///
    /// Returns a commit failure that states whether startup recovery must block writes.
    pub fn commit_profile_mutation(
        &self,
        prepared: &PreparedProfileMutation,
    ) -> Result<(), CommitFailure> {
        let current = self
            .files
            .read(prepared.target_path.clone())
            .map_err(|error| CommitFailure {
                error: PiRuntimeError::Platform(error),
                recovery_required: false,
            })?;
        let Some(current) = current else {
            return Err(CommitFailure {
                error: PiRuntimeError::ExternalChange,
                recovery_required: false,
            });
        };
        if sha256(&current) != prepared.old_revision {
            return Err(CommitFailure {
                error: PiRuntimeError::ExternalChange,
                recovery_required: false,
            });
        }
        if let Err(error) = self
            .files
            .replace(prepared.target_path.clone(), prepared.new_bytes.clone())
        {
            return Err(CommitFailure {
                error: PiRuntimeError::Platform(error),
                recovery_required: false,
            });
        }

        let verified = self.verify_profile_mutation(prepared);
        if let Err(error) = verified {
            let recovery_required = self.rollback_profile_mutation(prepared).is_err();
            return Err(CommitFailure {
                error,
                recovery_required,
            });
        }
        Ok(())
    }

    /// Restore the exact source bytes captured for a profile mutation.
    ///
    /// # Errors
    ///
    /// Returns a platform error when replacement or verification fails.
    pub fn rollback_profile_mutation(
        &self,
        prepared: &PreparedProfileMutation,
    ) -> Result<(), PiRuntimeError> {
        self.files
            .replace(prepared.target_path.clone(), prepared.old_bytes.clone())?;
        let restored = self.files.read(prepared.target_path.clone())?;
        if restored
            .as_deref()
            .is_some_and(|bytes| sha256(bytes) == prepared.old_revision)
        {
            Ok(())
        } else {
            Err(PiRuntimeError::VerificationFailed)
        }
    }

    fn prepare_profile_mutation(
        &self,
        kind: ProfileMutationKind,
        identity: &ManagedProfileIdentity,
        target_path: PathBuf,
        old_bytes: Vec<u8>,
        new_bytes: Vec<u8>,
    ) -> Result<PreparedProfileMutation, PiRuntimeError> {
        let id = Uuid::new_v4().to_string();
        let old_revision = sha256(&old_bytes);
        let new_revision = sha256(&new_bytes);
        let backup_path = self
            .backups_dir
            .join("config")
            .join(format!("{id}-models.json"));
        self.files
            .write_new(backup_path.clone(), old_bytes.clone())?;
        Ok(PreparedProfileMutation {
            id,
            kind,
            profile_id: identity.id.clone(),
            provider: identity.provider.clone(),
            model_id: identity.model_id.clone(),
            secret_ref_id: identity.secret_ref_id.clone(),
            target_path,
            backup_path,
            old_revision,
            new_revision,
            old_bytes,
            new_bytes,
        })
    }

    fn verify_profile_mutation(
        &self,
        prepared: &PreparedProfileMutation,
    ) -> Result<(), PiRuntimeError> {
        let current = self
            .files
            .read(prepared.target_path.clone())?
            .ok_or(PiRuntimeError::VerificationFailed)?;
        if sha256(&current) != prepared.new_revision {
            return Err(PiRuntimeError::VerificationFailed);
        }
        let document = ParsedDocument::parse(&current)?;
        let provider_present = provider_exists(&document.value, &prepared.provider);
        let verified = match prepared.kind {
            ProfileMutationKind::Upsert => provider_present,
            ProfileMutationKind::Delete => !provider_present,
        };
        verified
            .then_some(())
            .ok_or(PiRuntimeError::VerificationFailed)
    }

    fn secret_command(&self, secret_ref_id: &str) -> String {
        secret_command(&self.secret_helper, secret_ref_id)
    }

    fn verify_prepared_switch(
        &self,
        prepared: &PreparedModelSwitch,
    ) -> Result<ModelInventoryDto, PiRuntimeError> {
        let inventory = self.model_inventory()?;
        let verified = inventory.models.iter().any(|model| {
            model.provider == prepared.provider
                && model.model_id == prepared.model_id
                && match prepared.settings.scope {
                    Scope::Global => model.current_global,
                    Scope::Project => model.current_project,
                    Scope::Unavailable => false,
                }
        });
        if verified {
            Ok(inventory)
        } else {
            Err(PiRuntimeError::VerificationFailed)
        }
    }

    fn verify_prepared_thinking_level(
        &self,
        prepared: &PreparedThinkingLevelUpdate,
    ) -> Result<ModelInventoryDto, PiRuntimeError> {
        let inventory = self.model_inventory()?;
        let scoped_level = match prepared.settings.scope {
            Scope::Global => inventory.global_thinking_level,
            Scope::Project => inventory.project_thinking_level,
            Scope::Unavailable => None,
        };
        if scoped_level == Some(prepared.level) {
            Ok(inventory)
        } else {
            Err(PiRuntimeError::VerificationFailed)
        }
    }

    fn discover_installation_cached(&self) -> Result<PiInstallation, PiRuntimeError> {
        let mut entry = self
            .caches
            .installation
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some((cached_at, installation)) = entry.as_ref() {
            if cached_at.elapsed() < PROCESS_CACHE_TTL {
                return Ok(installation.clone());
            }
        }
        let installation = self.discover_installation()?;
        *entry = Some((Instant::now(), installation.clone()));
        Ok(installation)
    }

    fn discover_installation(&self) -> Result<PiInstallation, PiRuntimeError> {
        let candidates = self.executables.locate("pi")?;
        if candidates.is_empty() {
            return Ok(PiInstallation {
                detection: PiDetection::Missing,
                version: None,
                command: None,
                diagnostics: vec![diagnostic(
                    "pi.missing",
                    "Pi was not found in the configured path or PATH.",
                    DiagnosticSeverity::Warning,
                )],
            });
        }

        for candidate in candidates {
            let mut args = candidate.prefix_args.clone();
            args.push(OsString::from("--version"));
            let request = ProcessRequest {
                program: candidate.path.clone(),
                args,
                cwd: self.working_dir.clone(),
                environment: vec![(OsString::from("PI_OFFLINE"), OsString::from("1"))],
                timeout: Duration::from_secs(4),
                max_output_bytes: 64 * 1024,
            };
            let Ok(output) = self.process.run(&request) else {
                continue;
            };
            if !output.success {
                continue;
            }
            let Ok(stdout) = String::from_utf8(output.stdout) else {
                continue;
            };
            let Some(version) = parse_version(&stdout) else {
                continue;
            };
            let supported = version.starts_with(SUPPORTED_PI_VERSION_PREFIX);
            return Ok(PiInstallation {
                detection: if supported {
                    PiDetection::Available
                } else {
                    PiDetection::Unsupported
                },
                version: Some(version),
                command: Some(candidate),
                diagnostics: if supported {
                    Vec::new()
                } else {
                    vec![diagnostic(
                        "pi.version_unsupported",
                        "This Pi version has not been verified for configuration writes.",
                        DiagnosticSeverity::Warning,
                    )]
                },
            });
        }

        Ok(PiInstallation {
            detection: PiDetection::PermissionDenied,
            version: None,
            command: None,
            diagnostics: vec![diagnostic(
                "pi.probe_failed",
                "Pi was found but could not be executed safely.",
                DiagnosticSeverity::Error,
            )],
        })
    }

    fn list_models(
        &self,
        command: &ExecutableCandidate,
    ) -> Result<Vec<ListedModel>, PiRuntimeError> {
        let mut args = command.prefix_args.clone();
        args.extend([
            OsString::from("--offline"),
            OsString::from("--no-approve"),
            OsString::from("--list-models"),
        ]);
        let request = ProcessRequest {
            program: command.path.clone(),
            args,
            cwd: self.working_dir.clone(),
            environment: vec![(OsString::from("PI_OFFLINE"), OsString::from("1"))],
            timeout: Duration::from_secs(8),
            max_output_bytes: 2 * 1024 * 1024,
        };
        let output = self.process.run(&request)?;
        if !output.success {
            return Err(PiRuntimeError::Process(ProcessError::ReaderStopped));
        }
        let stdout = String::from_utf8(output.stdout)
            .map_err(|_| PiRuntimeError::Process(ProcessError::ReaderStopped))?;
        Ok(parse_model_list(&stdout))
    }

    fn list_models_or_diagnose(
        &self,
        command: &ExecutableCandidate,
        models_revision: Option<&str>,
        diagnostics: &mut Vec<DiagnosticDto>,
    ) -> Vec<ListedModel> {
        let key: ModelListCacheKey = (
            command.path.clone(),
            command.prefix_args.clone(),
            models_revision.map(ToOwned::to_owned),
        );
        let mut entry = self
            .caches
            .model_list
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let models = match entry.as_ref() {
            Some(cached) if cached.cached_at.elapsed() < PROCESS_CACHE_TTL && cached.key == key => {
                cached.models.clone()
            }
            _ => {
                let models = self.list_models(command).ok();
                *entry = Some(CachedModelList {
                    cached_at: Instant::now(),
                    key,
                    models: models.clone(),
                });
                models
            }
        };
        drop(entry);
        models.unwrap_or_else(|| {
            diagnostics.push(diagnostic(
                "pi.models_list_failed",
                "Pi's available model list could not be read.",
                DiagnosticSeverity::Warning,
            ));
            Vec::new()
        })
    }

    fn observe_source(&self, path: &Path, code: &str) -> SourceObservation {
        match self.files.read(path.to_path_buf()) {
            Ok(Some(bytes)) => match ParsedDocument::parse(&bytes) {
                Ok(document) => SourceObservation {
                    document: Some(document),
                    diagnostics: Vec::new(),
                },
                Err(_) => SourceObservation {
                    document: None,
                    diagnostics: vec![diagnostic(
                        code,
                        "A Pi configuration file is invalid and remains read-only.",
                        DiagnosticSeverity::Error,
                    )],
                },
            },
            Ok(None) => SourceObservation {
                document: None,
                diagnostics: Vec::new(),
            },
            Err(_) => SourceObservation {
                document: None,
                diagnostics: vec![diagnostic(
                    code,
                    "A Pi configuration file could not be read.",
                    DiagnosticSeverity::Error,
                )],
            },
        }
    }

    fn resolve_project_trust(
        &self,
        agent_dir: &Path,
        global: &SourceObservation,
        project: &SourceObservation,
    ) -> bool {
        if project.document.is_none() {
            return true;
        }
        let trust_path = agent_dir.join("trust.json");
        if let Ok(Some(bytes)) = self.files.read(trust_path) {
            if let Ok(document) = ParsedDocument::parse(&bytes) {
                if let Some(object) = document.value.as_object() {
                    for ancestor in self.working_dir.ancestors() {
                        let normalized = normalize_path(ancestor);
                        if let Some((_, value)) = object
                            .iter()
                            .find(|(path, _)| normalize_path(Path::new(path)) == normalized)
                        {
                            if let Some(decision) = value.as_bool() {
                                return decision;
                            }
                        }
                    }
                }
            }
        }
        global
            .document
            .as_ref()
            .and_then(|document| document.value.get("defaultProjectTrust"))
            .and_then(Value::as_str)
            == Some("always")
    }
}

fn inventory_diagnostics(
    installation: &PiInstallation,
    global: &SourceObservation,
    models: &SourceObservation,
    project: &SourceObservation,
    project_trusted: bool,
) -> Vec<DiagnosticDto> {
    let mut diagnostics = installation.diagnostics.clone();
    diagnostics.extend(global.diagnostics.clone());
    diagnostics.extend(models.diagnostics.clone());
    diagnostics.extend(project.diagnostics.clone());
    if project.document.is_some() && !project_trusted {
        diagnostics.push(diagnostic(
            "pi.project_untrusted",
            "Project configuration is present but is not trusted by Pi.",
            DiagnosticSeverity::Warning,
        ));
    }
    diagnostics
}

fn resolve_secret_helper_path() -> PathBuf {
    let file_name = if cfg!(target_os = "windows") {
        "pi-switch-secret.exe"
    } else {
        "pi-switch-secret"
    };
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_default()
        .join(file_name)
}

fn secret_command(helper: &Path, secret_ref_id: &str) -> String {
    #[cfg(target_os = "windows")]
    {
        let helper = helper.to_string_lossy().replace('\\', "/");
        format!("!\"{helper}\" get \"{secret_ref_id}\"")
    }
    #[cfg(not(target_os = "windows"))]
    {
        let helper = helper.to_string_lossy().replace('\'', "'\\''");
        format!("!'{helper}' get '{secret_ref_id}'")
    }
}

fn validate_profile_input(
    input: &UpsertModelProfileInputDto,
    updating: bool,
) -> Result<(), PiRuntimeError> {
    if !valid_identifier(&input.provider, 64, false) {
        return Err(PiRuntimeError::ProfileInvalid { field: "provider" });
    }
    if !valid_identifier(&input.model_id, 256, true) {
        return Err(PiRuntimeError::ProfileInvalid { field: "modelId" });
    }
    let display_name = input.display_name.trim();
    if display_name.is_empty()
        || display_name.chars().count() > 128
        || display_name.chars().any(char::is_control)
    {
        return Err(PiRuntimeError::ProfileInvalid {
            field: "displayName",
        });
    }
    if !valid_managed_base_url(input.base_url.trim()) {
        return Err(PiRuntimeError::ProfileInvalid { field: "baseUrl" });
    }
    if input.context_window == 0 || input.context_window > 10_000_000 {
        return Err(PiRuntimeError::ProfileInvalid {
            field: "contextWindow",
        });
    }
    if input.max_tokens == 0 || input.max_tokens > input.context_window {
        return Err(PiRuntimeError::ProfileInvalid { field: "maxTokens" });
    }
    if input.max_maps_to_ultra && !input.reasoning {
        return Err(PiRuntimeError::ProfileInvalid {
            field: "maxMapsToUltra",
        });
    }
    match input.credential.as_deref() {
        Some(value)
            if value.trim().is_empty()
                || value.len() > 32 * 1024
                || value.chars().any(char::is_control) =>
        {
            Err(PiRuntimeError::ProfileInvalid {
                field: "credential",
            })
        }
        None if !updating => Err(PiRuntimeError::ProfileInvalid {
            field: "credential",
        }),
        _ => Ok(()),
    }
}

fn valid_identifier(value: &str, maximum: usize, model: bool) -> bool {
    !value.is_empty()
        && value.len() <= maximum
        && value.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '.' | '_' | '-')
                || (model && matches!(character, '/' | ':'))
        })
}

fn valid_managed_base_url(value: &str) -> bool {
    let Ok(url) = Url::parse(value) else {
        return false;
    };
    matches!(url.scheme(), "http" | "https")
        && url.host_str().is_some()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none()
}

fn provider_exists(value: &Value, provider: &str) -> bool {
    value
        .get("providers")
        .and_then(Value::as_object)
        .is_some_and(|providers| providers.contains_key(provider))
}

fn profile_dto_from_value(
    value: &Value,
    identity: &ManagedProfileIdentity,
    expected_command: &str,
) -> ModelProfileDto {
    let fallback = || ModelProfileDto {
        id: identity.id.clone(),
        provider: identity.provider.clone(),
        model_id: identity.model_id.clone(),
        display_name: identity.model_id.clone(),
        base_url: None,
        api_kind: None,
        auth_header: false,
        reasoning: false,
        images: false,
        max_maps_to_ultra: false,
        context_window: None,
        max_tokens: None,
        credential_state: CredentialState::Missing,
        sort_order: identity.sort_order,
        in_sync: false,
    };
    let Some(provider) = value
        .get("providers")
        .and_then(Value::as_object)
        .and_then(|providers| providers.get(&identity.provider))
        .and_then(Value::as_object)
    else {
        return fallback();
    };
    let Some(models) = provider.get("models").and_then(Value::as_array) else {
        return fallback();
    };
    let Some(model) = models.iter().find_map(|model| {
        let model = model.as_object()?;
        (model.get("id").and_then(Value::as_str) == Some(identity.model_id.as_str()))
            .then_some(model)
    }) else {
        return fallback();
    };

    let raw_base_url = provider.get("baseUrl").and_then(Value::as_str);
    let base_url = raw_base_url
        .filter(|value| valid_managed_base_url(value))
        .map(ToOwned::to_owned);
    let api_kind = provider
        .get("api")
        .and_then(Value::as_str)
        .and_then(parse_api_kind);
    let raw_credential = provider.get("apiKey").and_then(Value::as_str);
    let credential_state = credential_state(provider.get("apiKey"));
    let context_window = model
        .get("contextWindow")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let max_tokens = model
        .get("maxTokens")
        .and_then(Value::as_u64)
        .and_then(|value| u32::try_from(value).ok());
    let display_name = model
        .get("name")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty() && value.chars().count() <= 128)
        .unwrap_or(&identity.model_id)
        .to_owned();
    let auth_header = provider
        .get("authHeader")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reasoning = model
        .get("reasoning")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let images = model
        .get("input")
        .and_then(Value::as_array)
        .is_some_and(|inputs| inputs.iter().any(|input| input.as_str() == Some("image")));
    let max_maps_to_ultra = model_max_maps_to_ultra(model);
    let in_sync = models.len() == 1
        && base_url.is_some()
        && api_kind.is_some()
        && context_window.is_some()
        && max_tokens.is_some()
        && raw_credential == Some(expected_command)
        && identity.secret_present;

    ModelProfileDto {
        id: identity.id.clone(),
        provider: identity.provider.clone(),
        model_id: identity.model_id.clone(),
        display_name,
        base_url,
        api_kind,
        auth_header,
        reasoning,
        images,
        max_maps_to_ultra,
        context_window,
        max_tokens,
        credential_state,
        sort_order: identity.sort_order,
        in_sync,
    }
}

fn parse_api_kind(value: &str) -> Option<ModelApiKind> {
    match value {
        "openai-completions" => Some(ModelApiKind::OpenAiCompletions),
        "openai-responses" => Some(ModelApiKind::OpenAiResponses),
        "anthropic-messages" => Some(ModelApiKind::AnthropicMessages),
        "google-generative-ai" => Some(ModelApiKind::GoogleGenerativeAi),
        _ => None,
    }
}

fn resolve_agent_dir(working_dir: &Path) -> PathBuf {
    if let Some(configured) = env::var_os("PI_CODING_AGENT_DIR") {
        let path = PathBuf::from(configured);
        return if path.is_absolute() {
            path
        } else {
            working_dir.join(path)
        };
    }
    let profile = env::var_os(if cfg!(target_os = "windows") {
        "USERPROFILE"
    } else {
        "HOME"
    })
    .map_or_else(|| working_dir.to_path_buf(), PathBuf::from);
    profile.join(".pi").join("agent")
}

fn defaults_from_source(source: &SourceObservation) -> (Option<String>, Option<String>) {
    let value = source.document.as_ref().map(|document| &document.value);
    let provider = value
        .and_then(|value| value.get("defaultProvider"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let model = value
        .and_then(|value| value.get("defaultModel"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    (provider, model)
}

fn thinking_level_from_source(source: &SourceObservation) -> Option<ThinkingLevel> {
    source
        .document
        .as_ref()
        .and_then(|document| document.value.get("defaultThinkingLevel"))
        .and_then(Value::as_str)
        .and_then(ThinkingLevel::from_pi_value)
}

fn scoped_thinking_levels(
    global: &SourceObservation,
    project: &SourceObservation,
    project_trusted: bool,
) -> (Option<ThinkingLevel>, Option<ThinkingLevel>, ThinkingLevel) {
    let global_level = thinking_level_from_source(global);
    let project_level = project_trusted
        .then(|| thinking_level_from_source(project))
        .flatten();
    let effective_level = project_level
        .or(global_level)
        .unwrap_or(ThinkingLevel::Medium);
    (global_level, project_level, effective_level)
}

fn source_revision(source: &SourceObservation) -> Option<String> {
    source
        .document
        .as_ref()
        .map(|document| document.revision.clone())
}

fn custom_models(
    source: &SourceObservation,
    diagnostics: &mut Vec<DiagnosticDto>,
) -> Vec<CustomModel> {
    let Some(document) = &source.document else {
        return Vec::new();
    };
    let Some(providers) = document.value.get("providers").and_then(Value::as_object) else {
        if document.value.get("providers").is_some() {
            diagnostics.push(diagnostic(
                "pi.models.providers_invalid",
                "Custom model providers must be a JSON object.",
                DiagnosticSeverity::Error,
            ));
        }
        return Vec::new();
    };

    let mut output = Vec::new();
    for (provider_id, provider) in providers {
        let Some(provider) = provider.as_object() else {
            diagnostics.push(diagnostic(
                "pi.models.provider_invalid",
                "A custom model provider is invalid and was skipped.",
                DiagnosticSeverity::Warning,
            ));
            continue;
        };
        let provider_api = provider.get("api").and_then(Value::as_str);
        let credential_state = credential_state(provider.get("apiKey"));
        let Some(models) = provider.get("models").and_then(Value::as_array) else {
            continue;
        };
        for model in models {
            let Some(model) = model.as_object() else {
                diagnostics.push(diagnostic(
                    "pi.models.model_invalid",
                    "A custom model entry is invalid and was skipped.",
                    DiagnosticSeverity::Warning,
                ));
                continue;
            };
            let Some(model_id) = model
                .get("id")
                .and_then(Value::as_str)
                .filter(|value| !value.is_empty())
            else {
                diagnostics.push(diagnostic(
                    "pi.models.model_id_missing",
                    "A custom model without an ID was skipped.",
                    DiagnosticSeverity::Warning,
                ));
                continue;
            };
            if provider_id.len() > 256 || model_id.len() > 512 {
                diagnostics.push(diagnostic(
                    "pi.models.identifier_too_long",
                    "A custom model identifier is too long and was skipped.",
                    DiagnosticSeverity::Warning,
                ));
                continue;
            }
            let requested_api = model.get("api").and_then(Value::as_str).or(provider_api);
            let api_kind = requested_api
                .filter(|api| SUPPORTED_APIS.contains(api))
                .map(ToOwned::to_owned);
            if requested_api.is_some() && api_kind.is_none() {
                diagnostics.push(diagnostic(
                    "pi.models.api_unsupported",
                    "A custom model uses an unsupported API type.",
                    DiagnosticSeverity::Warning,
                ));
            }
            let display_name = model
                .get("name")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty() && name.len() <= 256)
                .unwrap_or(model_id)
                .to_owned();
            let max_maps_to_ultra = model_max_maps_to_ultra(model);
            output.push(CustomModel {
                provider: provider_id.clone(),
                model_id: model_id.to_owned(),
                display_name,
                api_kind,
                credential_state,
                max_maps_to_ultra,
            });
        }
    }
    output
}

fn model_max_maps_to_ultra(model: &serde_json::Map<String, Value>) -> bool {
    model
        .get("thinkingLevelMap")
        .and_then(Value::as_object)
        .and_then(|mapping| mapping.get("max"))
        .and_then(Value::as_str)
        == Some("ultra")
}

fn credential_state(value: Option<&Value>) -> CredentialState {
    let Some(value) = value.and_then(Value::as_str) else {
        return CredentialState::Missing;
    };
    if value.starts_with('!') {
        CredentialState::CommandReference
    } else if (value.starts_with('$') && !value.starts_with("$$") && !value.starts_with("$!"))
        || value.contains("${")
    {
        CredentialState::EnvironmentReference
    } else {
        CredentialState::LiteralPresent
    }
}

fn merge_models(
    listed: Vec<ListedModel>,
    custom: Vec<CustomModel>,
    global_defaults: &(Option<String>, Option<String>),
    project_defaults: &(Option<String>, Option<String>),
    effective_provider: Option<&str>,
    effective_model: Option<&str>,
) -> Vec<ModelOptionDto> {
    let available: HashMap<(String, String), ListedModel> = listed
        .iter()
        .cloned()
        .map(|model| ((model.provider.clone(), model.model_id.clone()), model))
        .collect();
    let mut models: BTreeMap<(String, String), ModelOptionDto> = BTreeMap::new();

    for model in listed {
        let key = (model.provider.clone(), model.model_id.clone());
        models.insert(
            key,
            model_dto(
                &model.provider,
                &model.model_id,
                &model.model_id,
                None,
                ModelOrigin::BuiltIn,
                CredentialState::External,
                true,
                Some(model.context_window_label),
                Some(model.max_output_label),
                Some(model.thinking),
                Some(model.images),
                false,
                global_defaults,
                project_defaults,
                effective_provider,
                effective_model,
            ),
        );
    }

    for model in custom {
        let key = (model.provider.clone(), model.model_id.clone());
        let listed = available.get(&key);
        models.insert(
            key,
            model_dto(
                &model.provider,
                &model.model_id,
                &model.display_name,
                model.api_kind,
                ModelOrigin::Custom,
                model.credential_state,
                listed.is_some(),
                listed.map(|value| value.context_window_label.clone()),
                listed.map(|value| value.max_output_label.clone()),
                listed.map(|value| value.thinking),
                listed.map(|value| value.images),
                model.max_maps_to_ultra,
                global_defaults,
                project_defaults,
                effective_provider,
                effective_model,
            ),
        );
    }

    for defaults in [global_defaults, project_defaults] {
        let (Some(provider), Some(model_id)) = (&defaults.0, &defaults.1) else {
            continue;
        };
        let key = (provider.clone(), model_id.clone());
        models.entry(key).or_insert_with(|| {
            model_dto(
                provider,
                model_id,
                model_id,
                None,
                ModelOrigin::ConfiguredReference,
                CredentialState::Missing,
                false,
                None,
                None,
                None,
                None,
                false,
                global_defaults,
                project_defaults,
                effective_provider,
                effective_model,
            )
        });
    }

    models.into_values().collect()
}

#[allow(clippy::too_many_arguments)]
fn model_dto(
    provider: &str,
    model_id: &str,
    display_name: &str,
    api_kind: Option<String>,
    origin: ModelOrigin,
    credential_state: CredentialState,
    available: bool,
    context_window_label: Option<String>,
    max_output_label: Option<String>,
    thinking: Option<bool>,
    images: Option<bool>,
    max_maps_to_ultra: bool,
    global_defaults: &(Option<String>, Option<String>),
    project_defaults: &(Option<String>, Option<String>),
    effective_provider: Option<&str>,
    effective_model: Option<&str>,
) -> ModelOptionDto {
    ModelOptionDto {
        stable_id: format!("{provider}\u{1f}{model_id}"),
        provider: provider.to_owned(),
        model_id: model_id.to_owned(),
        display_name: display_name.to_owned(),
        api_kind,
        origin,
        credential_state,
        available,
        context_window_label,
        max_output_label,
        thinking,
        images,
        max_maps_to_ultra,
        current_global: defaults_match(global_defaults, provider, model_id),
        current_project: defaults_match(project_defaults, provider, model_id),
        current_effective: effective_provider == Some(provider)
            && effective_model == Some(model_id),
    }
}

fn defaults_match(
    defaults: &(Option<String>, Option<String>),
    provider: &str,
    model_id: &str,
) -> bool {
    defaults.0.as_deref() == Some(provider) && defaults.1.as_deref() == Some(model_id)
}

fn parse_version(output: &str) -> Option<String> {
    output
        .split_whitespace()
        .find(|token| {
            token
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_digit())
                && token.chars().filter(|character| *character == '.').count() >= 2
        })
        .map(|token| {
            token.trim_matches(|character: char| {
                !character.is_ascii_alphanumeric() && character != '.'
            })
        })
        .filter(|token| !token.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_model_list(output: &str) -> Vec<ListedModel> {
    output
        .lines()
        .skip_while(|line| !line.trim_start().starts_with("provider"))
        .skip(1)
        .filter_map(|line| {
            let columns: Vec<_> = line.split_whitespace().collect();
            (columns.len() >= 6).then(|| ListedModel {
                provider: columns[0].to_owned(),
                model_id: columns[1].to_owned(),
                context_window_label: columns[2].to_owned(),
                max_output_label: columns[3].to_owned(),
                thinking: columns[4] == "yes",
                images: columns[5] == "yes",
            })
        })
        .collect()
}

fn project_label(path: &Path) -> String {
    path.file_name()
        .and_then(|value| value.to_str())
        .filter(|value| !value.is_empty())
        .unwrap_or("Project")
        .to_owned()
}

fn normalize_path(path: &Path) -> String {
    let mut value = path.to_string_lossy().into_owned();
    if let Some(stripped) = value.strip_prefix(r"\\?\") {
        value = stripped.to_owned();
    }
    if cfg!(target_os = "windows") {
        value = value.replace('/', "\\").to_lowercase();
    }
    value.trim_end_matches(['/', '\\']).to_owned()
}

fn diagnostic(code: &str, message: &str, severity: DiagnosticSeverity) -> DiagnosticDto {
    DiagnosticDto {
        code: code.to_owned(),
        message: message.to_owned(),
        severity,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;
    use crate::infrastructure::{
        platform::{
            AtomicFilePort, ExecutableCandidate, FakePlatform, PlatformCapability, PlatformError,
        },
        process::ProcessOutput,
    };

    enum ReplaceInjection {
        FailOnce,
        DropWriteOnce,
    }

    struct InjectingFiles {
        inner: Arc<FakePlatform>,
        injection: Mutex<Option<ReplaceInjection>>,
    }

    impl InjectingFiles {
        fn new(inner: Arc<FakePlatform>, injection: ReplaceInjection) -> Self {
            Self {
                inner,
                injection: Mutex::new(Some(injection)),
            }
        }
    }

    impl AtomicFilePort for InjectingFiles {
        fn read(&self, path: PathBuf) -> Result<Option<Vec<u8>>, PlatformError> {
            self.inner.read(path)
        }

        fn write_new(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
            self.inner.write_new(path, contents)
        }

        fn replace(&self, path: PathBuf, contents: Vec<u8>) -> Result<(), PlatformError> {
            let injection = self
                .injection
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take();
            match injection {
                Some(ReplaceInjection::FailOnce) => Err(PlatformError::OperationFailed {
                    capability: PlatformCapability::AtomicFile,
                    safe_reason: "injected replace failure".to_owned(),
                }),
                Some(ReplaceInjection::DropWriteOnce) => Ok(()),
                None => self.inner.replace(path, contents),
            }
        }
    }

    struct FixtureProcessRunner;

    impl ProcessRunnerPort for FixtureProcessRunner {
        fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
            let args: Vec<_> = request
                .args
                .iter()
                .map(|value| value.to_string_lossy())
                .collect();
            let stdout = if args.iter().any(|arg| arg == "--version") {
                b"0.82.0\n".to_vec()
            } else {
                concat!(
                    "provider  model    context  max-out  thinking  images\n",
                    "custom    model-a  128K     32K      yes       no\n",
                    "custom    model-b  128K     32K      yes       yes\n",
                )
                .as_bytes()
                .to_vec()
            };
            Ok(ProcessOutput {
                success: true,
                exit_code: Some(0),
                stdout,
                stderr: Vec::new(),
            })
        }
    }

    #[derive(Default)]
    struct CountingProcessRunner {
        spawns: AtomicUsize,
    }

    impl ProcessRunnerPort for CountingProcessRunner {
        fn run(&self, request: &ProcessRequest) -> Result<ProcessOutput, ProcessError> {
            self.spawns.fetch_add(1, Ordering::SeqCst);
            FixtureProcessRunner.run(request)
        }
    }

    fn seed_switch_fixture(
        platform: &FakePlatform,
        working_dir: &Path,
        agent_dir: &Path,
    ) -> PathBuf {
        platform.seed_executable(
            "pi",
            ExecutableCandidate {
                name: "pi".to_owned(),
                path: PathBuf::from("fixture-pi"),
                prefix_args: Vec::new(),
                provenance: "fixture".to_owned(),
            },
        );
        let global_path = agent_dir.join("settings.json");
        platform
            .replace(
                global_path.clone(),
                br#"{
  "unknown": { "preserve": true },
  "defaultProvider": "custom",
  "defaultModel": "model-a"
}
"#
                .to_vec(),
            )
            .expect("global settings should seed");
        platform
            .replace(
                working_dir.join(".pi").join("settings.json"),
                b"{}\n".to_vec(),
            )
            .expect("project settings should seed");
        platform
            .replace(
                agent_dir.join("models.json"),
                br#"{
  "providers": {
    "custom": {
      "baseUrl": "https://provider.invalid/v1",
      "api": "openai-responses",
      "apiKey": "model-canary-secret",
      "models": [
        {"id":"model-a"},
        {"id":"model-b","name":"Model B","thinkingLevelMap":{"max":"ultra"}}
      ]
    }
  }
}
"#
                .to_vec(),
            )
            .expect("models should seed");
        platform
            .replace(
                agent_dir.join("trust.json"),
                serde_json::to_vec(&Value::Object(serde_json::Map::from_iter([(
                    working_dir.to_string_lossy().into_owned(),
                    Value::Bool(true),
                )])))
                .expect("trust fixture should serialize"),
            )
            .expect("trust should seed");
        global_path
    }

    struct ManagedProfileTestFixture {
        _directory: tempfile::TempDir,
        platform: Arc<FakePlatform>,
        service: PiRuntimeService,
        models_path: PathBuf,
    }

    fn managed_profile_test_fixture() -> ManagedProfileTestFixture {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let working_dir = directory.path().join("project");
        let agent_dir = directory.path().join("agent");
        let backups_dir = directory.path().join("backups");
        let helper_path = directory.path().join(if cfg!(target_os = "windows") {
            "pi-switch-secret.exe"
        } else {
            "pi-switch-secret"
        });
        std::fs::write(&helper_path, b"fixture helper").expect("helper fixture should exist");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        platform.seed_executable(
            "pi",
            ExecutableCandidate {
                name: "pi".to_owned(),
                path: PathBuf::from("fixture-pi"),
                prefix_args: Vec::new(),
                provenance: "fixture".to_owned(),
            },
        );
        let models_path = agent_dir.join("models.json");
        platform
            .replace(models_path.clone(), b"{\n  \"providers\": {}\n}\n".to_vec())
            .expect("models should seed");
        platform
            .replace(
                agent_dir.join("settings.json"),
                b"{\"defaultProjectTrust\":\"always\"}\n".to_vec(),
            )
            .expect("global settings should seed");
        let service = PiRuntimeService::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            platform.clone(),
            platform.clone(),
            Arc::new(FixtureProcessRunner),
            helper_path,
        );
        ManagedProfileTestFixture {
            _directory: directory,
            platform,
            service,
            models_path,
        }
    }

    #[test]
    fn parses_version_from_plain_or_labelled_output() {
        assert_eq!(parse_version("0.82.0\n").as_deref(), Some("0.82.0"));
        assert_eq!(
            parse_version("pi version 0.82.1").as_deref(),
            Some("0.82.1")
        );
        assert_eq!(parse_version("unknown"), None);
    }

    #[test]
    fn parses_the_verified_model_table_contract() {
        let output = "provider      model       context  max-out  thinking  images\ncustom        model-one   128K     16K      yes       no\n";
        let models = parse_model_list(output);
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].provider, "custom");
        assert_eq!(models[0].model_id, "model-one");
        assert!(models[0].thinking);
        assert!(!models[0].images);
    }

    #[test]
    fn classifies_credentials_without_returning_the_value() {
        assert_eq!(
            credential_state(Some(&Value::String("!broker get --id opaque".to_owned()))),
            CredentialState::CommandReference
        );
        assert_eq!(
            credential_state(Some(&Value::String("$MODEL_API_KEY".to_owned()))),
            CredentialState::EnvironmentReference
        );
        assert_eq!(
            credential_state(Some(&Value::String("canary-secret".to_owned()))),
            CredentialState::LiteralPresent
        );
    }

    #[test]
    fn discovers_and_switches_a_model_without_exposing_credentials() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let working_dir = directory.path().join("project");
        let agent_dir = directory.path().join("agent");
        let backups_dir = directory.path().join("backups");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(&platform, &working_dir, &agent_dir);

        let files: Arc<dyn AtomicFilePort> = platform.clone();
        let executables: Arc<dyn ExecutableLocatorPort> = platform.clone();
        let process: Arc<dyn ProcessRunnerPort> = Arc::new(FixtureProcessRunner);
        let service = PiRuntimeService::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            files,
            executables,
            process,
            std::env::current_exe().expect("test executable path should resolve"),
        );

        let inventory = service.model_inventory().expect("inventory should load");
        assert_eq!(inventory.pi_context.detection, PiDetection::Available);
        assert_eq!(inventory.models.len(), 2);
        assert!(inventory.project_writable);
        assert!(
            inventory
                .models
                .iter()
                .any(|model| model.model_id == "model-b" && model.max_maps_to_ultra)
        );
        let serialized = serde_json::to_string(&inventory).expect("inventory should serialize");
        assert!(!serialized.contains("model-canary-secret"));

        let prepared = service
            .prepare_model_switch(&SwitchModelInputDto {
                provider: "custom".to_owned(),
                model_id: "model-b".to_owned(),
                scope: Scope::Global,
                source_revision: inventory
                    .global_revision
                    .expect("global revision should exist"),
            })
            .expect("switch should prepare");
        let result = service
            .commit_model_switch(&prepared)
            .expect("switch should verify");
        assert_eq!(
            result.pi_context.effective_model_label.as_deref(),
            Some("custom / model-b")
        );

        let written = platform
            .read(global_path)
            .expect("settings should read")
            .expect("settings should exist");
        let text = String::from_utf8(written).expect("settings should remain UTF-8");
        assert!(text.contains("\"unknown\": { \"preserve\": true }"));
        assert!(text.contains("\"defaultModel\": \"model-b\""));
        assert!(
            platform
                .read(prepared.settings.backup_path)
                .expect("backup should read")
                .is_some()
        );
    }

    #[test]
    fn reuses_cached_process_results_until_invalidated() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let working_dir = directory.path().join("project");
        let agent_dir = directory.path().join("agent");
        let backups_dir = directory.path().join("backups");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        seed_switch_fixture(&platform, &working_dir, &agent_dir);
        let process = Arc::new(CountingProcessRunner::default());
        let service = PiRuntimeService::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            platform.clone(),
            platform,
            process.clone(),
            std::env::current_exe().expect("test executable path should resolve"),
        );

        service.model_inventory().expect("inventory should load");
        service.model_inventory().expect("inventory should reload");
        assert_eq!(process.spawns.load(Ordering::SeqCst), 2);

        service.invalidate_process_cache();
        service
            .model_inventory()
            .expect("inventory should re-probe");
        assert_eq!(process.spawns.load(Ordering::SeqCst), 4);
    }

    fn switch_service(
        directory: &tempfile::TempDir,
        platform: &Arc<FakePlatform>,
        files: Arc<dyn AtomicFilePort>,
    ) -> PiRuntimeService {
        PiRuntimeService::with_agent_dir(
            directory.path().join("project"),
            directory.path().join("agent"),
            directory.path().join("backups"),
            files,
            platform.clone(),
            Arc::new(FixtureProcessRunner),
            std::env::current_exe().expect("test executable path should resolve"),
        )
    }

    fn prepared_global_switch(service: &PiRuntimeService, model_id: &str) -> PreparedModelSwitch {
        let inventory = service.model_inventory().expect("inventory should load");
        service
            .prepare_model_switch(&SwitchModelInputDto {
                provider: "custom".to_owned(),
                model_id: model_id.to_owned(),
                scope: Scope::Global,
                source_revision: inventory
                    .global_revision
                    .expect("global revision should exist"),
            })
            .expect("switch should prepare")
    }

    #[test]
    fn rejects_a_stale_revision_before_touching_the_file() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(
            &platform,
            &directory.path().join("project"),
            &directory.path().join("agent"),
        );
        let original = platform
            .read(global_path.clone())
            .expect("settings should read")
            .expect("settings should exist");
        let service = switch_service(&directory, &platform, platform.clone());

        let Err(error) = service.prepare_model_switch(&SwitchModelInputDto {
            provider: "custom".to_owned(),
            model_id: "model-b".to_owned(),
            scope: Scope::Global,
            source_revision: "stale-revision".to_owned(),
        }) else {
            panic!("a stale revision must fail closed");
        };

        assert!(matches!(error, PiRuntimeError::ExternalChange));
        assert_eq!(
            platform
                .read(global_path)
                .expect("settings should read")
                .expect("settings should exist"),
            original
        );
    }

    #[test]
    fn detects_an_external_change_at_commit_without_overwriting_it() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(
            &platform,
            &directory.path().join("project"),
            &directory.path().join("agent"),
        );
        let service = switch_service(&directory, &platform, platform.clone());
        let prepared = prepared_global_switch(&service, "model-b");

        let external = b"{\"defaultProvider\":\"external\",\"defaultModel\":\"external-model\"}\n";
        platform
            .replace(global_path.clone(), external.to_vec())
            .expect("external edit should apply");

        let failure = service
            .commit_model_switch(&prepared)
            .expect_err("an external change must block the commit");
        assert!(matches!(failure.error, PiRuntimeError::ExternalChange));
        assert!(!failure.recovery_required);
        assert_eq!(
            platform
                .read(global_path)
                .expect("settings should read")
                .expect("settings should exist"),
            external.to_vec()
        );
    }

    #[test]
    fn injected_replace_failure_keeps_the_original_effective_model() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(
            &platform,
            &directory.path().join("project"),
            &directory.path().join("agent"),
        );
        let original = platform
            .read(global_path.clone())
            .expect("settings should read")
            .expect("settings should exist");
        let files = Arc::new(InjectingFiles::new(
            platform.clone(),
            ReplaceInjection::FailOnce,
        ));
        let service = switch_service(&directory, &platform, files);
        let prepared = prepared_global_switch(&service, "model-b");

        let failure = service
            .commit_model_switch(&prepared)
            .expect_err("an injected replace failure must surface");
        assert!(matches!(failure.error, PiRuntimeError::Platform(_)));
        assert!(!failure.recovery_required);
        assert_eq!(
            platform
                .read(global_path)
                .expect("settings should read")
                .expect("settings should exist"),
            original
        );
        let inventory = service.model_inventory().expect("inventory should reload");
        assert_eq!(
            inventory.pi_context.effective_model_label.as_deref(),
            Some("custom / model-a")
        );
    }

    #[test]
    fn failed_verification_rolls_back_to_the_original_bytes() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(
            &platform,
            &directory.path().join("project"),
            &directory.path().join("agent"),
        );
        let original = platform
            .read(global_path.clone())
            .expect("settings should read")
            .expect("settings should exist");
        let files = Arc::new(InjectingFiles::new(
            platform.clone(),
            ReplaceInjection::DropWriteOnce,
        ));
        let service = switch_service(&directory, &platform, files);
        let prepared = prepared_global_switch(&service, "model-b");

        let failure = service
            .commit_model_switch(&prepared)
            .expect_err("a failed verification must roll back");
        assert!(matches!(failure.error, PiRuntimeError::VerificationFailed));
        assert!(!failure.recovery_required);
        assert_eq!(
            platform
                .read(global_path)
                .expect("settings should read")
                .expect("settings should exist"),
            original
        );
        let inventory = service.model_inventory().expect("inventory should reload");
        assert_eq!(
            inventory.pi_context.effective_model_label.as_deref(),
            Some("custom / model-a")
        );
    }

    #[test]
    fn updates_all_supported_thinking_levels_recoverably() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let working_dir = directory.path().join("project");
        let agent_dir = directory.path().join("agent");
        let backups_dir = directory.path().join("backups");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        let global_path = seed_switch_fixture(&platform, &working_dir, &agent_dir);
        let service = PiRuntimeService::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            platform.clone(),
            platform.clone(),
            Arc::new(FixtureProcessRunner),
            std::env::current_exe().expect("test executable path should resolve"),
        );

        for level in [
            ThinkingLevel::Off,
            ThinkingLevel::Minimal,
            ThinkingLevel::Low,
            ThinkingLevel::Medium,
            ThinkingLevel::High,
            ThinkingLevel::Xhigh,
            ThinkingLevel::Max,
        ] {
            let inventory = service.model_inventory().expect("inventory should load");
            let prepared = service
                .prepare_thinking_level_update(&SetThinkingLevelInputDto {
                    level,
                    scope: Scope::Global,
                    source_revision: inventory
                        .global_revision
                        .expect("global revision should exist"),
                })
                .expect("thinking level should prepare");
            let context = service
                .commit_thinking_level_update(&prepared)
                .expect("thinking level should verify");
            assert_eq!(context.pi_context.effective_thinking_level, level);
        }

        let written = platform
            .read(global_path)
            .expect("settings should read")
            .expect("settings should exist");
        let text = String::from_utf8(written).expect("settings should remain UTF-8");
        assert!(text.contains("\"unknown\": { \"preserve\": true }"));
        assert!(text.contains("\"defaultThinkingLevel\": \"max\""));
    }

    #[test]
    fn verifies_the_written_scope_when_a_project_level_masks_global() {
        let directory = tempfile::tempdir().expect("temporary directory should exist");
        let working_dir = directory.path().join("project");
        let agent_dir = directory.path().join("agent");
        let backups_dir = directory.path().join("backups");
        let platform = Arc::new(FakePlatform::new(directory.path().join("app")));
        seed_switch_fixture(&platform, &working_dir, &agent_dir);
        platform
            .replace(
                working_dir.join(".pi").join("settings.json"),
                b"{\"defaultThinkingLevel\":\"high\"}\n".to_vec(),
            )
            .expect("project settings should update");
        let service = PiRuntimeService::with_agent_dir(
            working_dir,
            agent_dir,
            backups_dir,
            platform.clone(),
            platform.clone(),
            Arc::new(FixtureProcessRunner),
            std::env::current_exe().expect("test executable path should resolve"),
        );

        let inventory = service.model_inventory().expect("inventory should load");
        assert_eq!(
            inventory.pi_context.effective_thinking_level,
            ThinkingLevel::High
        );
        let prepared = service
            .prepare_thinking_level_update(&SetThinkingLevelInputDto {
                level: ThinkingLevel::Max,
                scope: Scope::Global,
                source_revision: inventory
                    .global_revision
                    .expect("global revision should exist"),
            })
            .expect("global thinking level should prepare");
        let context = service
            .commit_thinking_level_update(&prepared)
            .expect("scoped verification should succeed");
        assert_eq!(
            context.pi_context.effective_thinking_level,
            ThinkingLevel::High
        );

        let refreshed = service.model_inventory().expect("inventory should refresh");
        assert_eq!(refreshed.global_thinking_level, Some(ThinkingLevel::Max));
        assert_eq!(refreshed.project_thinking_level, Some(ThinkingLevel::High));
    }

    #[test]
    fn creates_updates_and_deletes_a_managed_profile_without_serializing_a_secret() {
        let ManagedProfileTestFixture {
            _directory,
            platform,
            service,
            models_path,
        } = managed_profile_test_fixture();
        let inventory = service.model_inventory().expect("inventory should load");
        let identity = ManagedProfileIdentity {
            id: Uuid::new_v4().to_string(),
            provider: "managed".to_owned(),
            model_id: "model-a".to_owned(),
            secret_ref_id: Uuid::new_v4().to_string(),
            sort_order: 0,
            secret_present: true,
        };
        let input = UpsertModelProfileInputDto {
            profile_id: None,
            provider: identity.provider.clone(),
            model_id: identity.model_id.clone(),
            display_name: "Managed A".to_owned(),
            base_url: "https://provider.invalid/v1".to_owned(),
            api_kind: ModelApiKind::OpenAiResponses,
            auth_header: true,
            reasoning: true,
            images: false,
            max_maps_to_ultra: true,
            context_window: 128_000,
            max_tokens: 16_384,
            credential: Some("profile-canary-secret".to_owned()),
            source_revision: inventory
                .models_revision
                .expect("models revision should exist"),
        };
        let prepared = service
            .prepare_profile_upsert(None, &identity, &input)
            .expect("profile create should prepare");
        service
            .commit_profile_mutation(&prepared)
            .expect("profile create should commit");
        let profile = service
            .model_profile(&identity)
            .expect("managed profile should project");
        let serialized = serde_json::to_string(&profile).expect("profile should serialize");
        assert!(profile.in_sync);
        assert!(profile.max_maps_to_ultra);
        assert!(!serialized.contains("profile-canary-secret"));

        let after_create = service.model_inventory().expect("inventory should refresh");
        let delete = service
            .prepare_profile_delete(
                &identity,
                &DeleteModelProfileInputDto {
                    profile_id: identity.id.clone(),
                    source_revision: after_create
                        .models_revision
                        .expect("models revision should refresh"),
                },
            )
            .expect("profile delete should prepare");
        service
            .commit_profile_mutation(&delete)
            .expect("profile delete should commit");
        let written = platform
            .read(models_path)
            .expect("models should read")
            .expect("models should exist");
        assert!(!String::from_utf8_lossy(&written).contains("\"managed\""));
    }
}
