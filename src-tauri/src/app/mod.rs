use std::{
    path::Path,
    sync::Arc,
    sync::{Mutex, MutexGuard},
};

use crate::{
    contracts::{
        AppBootstrapDto, AppEnvironment, AppError, DeleteModelProfileInputDto, DiagnosticDto,
        DiagnosticSeverity, ModelInventoryDto, ModelProfileMutationResultDto,
        ReorderModelProfilesInputDto, Scope, SetThinkingLevelInputDto, SetThinkingLevelResultDto,
        SwitchModelInputDto, SwitchModelResultDto, UpsertModelProfileInputDto,
    },
    domains::pi_runtime::{
        ManagedProfileIdentity, PiRuntimeError, PiRuntimeService, PreparedProfileMutation,
    },
    infrastructure::{
        database::{Database, ModelProfileRecord, NewConfigOperation},
        platform::{
            AtomicFilePort, ExecutableLocatorPort, SecretStorePort, SecretValue, SystemPlatform,
        },
        process::{ProcessRunnerPort, SystemProcessRunner},
    },
};

pub struct AppState {
    environment: AppEnvironment,
    runtime: PiRuntimeService,
    secrets: Arc<dyn SecretStorePort>,
    database: Mutex<Database>,
}

impl AppState {
    /// Initialize application-owned state and the read-only Pi observation service.
    ///
    /// # Errors
    ///
    /// Returns a safe application error when the app database cannot be opened.
    pub fn initialize(app_data_dir: &Path) -> Result<Self, AppError> {
        let database = Database::open(app_data_dir.join("pi-switch.db"))?;
        let working_dir = std::env::current_dir().map_err(|error| {
            AppError::diagnostic(
                "platform.working_directory_unavailable",
                "The current project location could not be resolved.",
                true,
                &error.to_string(),
            )
        })?;
        let platform = Arc::new(SystemPlatform::new(app_data_dir.to_path_buf()));
        let files: Arc<dyn AtomicFilePort> = platform.clone();
        let executables: Arc<dyn ExecutableLocatorPort> = platform.clone();
        let secrets: Arc<dyn SecretStorePort> = platform;
        let process: Arc<dyn ProcessRunnerPort> = Arc::new(SystemProcessRunner);
        let runtime = PiRuntimeService::new(
            working_dir,
            app_data_dir.join("backups"),
            files,
            executables,
            process,
        );

        Ok(Self {
            environment: current_environment(),
            runtime,
            secrets,
            database: Mutex::new(database),
        })
    }

    /// Read the current Pi/runtime bootstrap state.
    ///
    /// # Errors
    ///
    /// Returns a safe application error when Pi observation or recovery metadata fails.
    pub fn bootstrap(&self) -> Result<AppBootstrapDto, AppError> {
        let inventory = self.model_inventory()?;
        let recovery_required = self
            .database()?
            .has_unfinished_config_operation()
            .map_err(AppError::from)?;
        let diagnostics_count = u32::try_from(inventory.diagnostics.len()).unwrap_or(u32::MAX);
        Ok(AppBootstrapDto {
            app_version: env!("CARGO_PKG_VERSION").to_owned(),
            environment: self.environment,
            pi_context: inventory.pi_context,
            recovery_required,
            diagnostics_count,
        })
    }

    /// Read the current renderer-safe model inventory.
    ///
    /// # Errors
    ///
    /// Returns a safe application error when the runtime cannot be observed.
    pub fn model_inventory(&self) -> Result<ModelInventoryDto, AppError> {
        let mut inventory = self
            .runtime
            .model_inventory()
            .map_err(|error| runtime_app_error(&error))?;
        self.attach_managed_profiles(&mut inventory)?;
        Ok(inventory)
    }

    /// Re-probe the Pi CLI by dropping cached process results, then re-observe.
    ///
    /// # Errors
    ///
    /// Returns a safe application error when the runtime cannot be observed.
    pub fn refresh_model_inventory(&self) -> Result<ModelInventoryDto, AppError> {
        self.runtime.invalidate_process_cache();
        self.model_inventory()
    }

    fn attach_managed_profiles(&self, inventory: &mut ModelInventoryDto) -> Result<(), AppError> {
        let records = self.database()?.model_profiles()?;
        for record in records {
            match self.runtime.model_profile(&managed_identity(&record)) {
                Ok(profile) => inventory.managed_profiles.push(profile),
                Err(_) => inventory.diagnostics.push(DiagnosticDto {
                    code: "pi.models.managed_profile_unreadable".to_owned(),
                    message: "A managed model profile changed and remains read-only.".to_owned(),
                    severity: DiagnosticSeverity::Warning,
                }),
            }
        }
        Ok(())
    }

    /// Switch Pi's scoped default model through the recoverable mutation protocol.
    ///
    /// # Errors
    ///
    /// Returns a stable application error when validation, persistence, replacement,
    /// verification, or rollback fails.
    pub fn switch_model(
        &self,
        input: &SwitchModelInputDto,
    ) -> Result<SwitchModelResultDto, AppError> {
        self.ensure_mutations_available()?;

        let prepared = self
            .runtime
            .prepare_model_switch(input)
            .map_err(|error| runtime_app_error(&error))?;
        let scope = match prepared.settings.scope {
            Scope::Global => "global",
            Scope::Project => "project",
            Scope::Unavailable => {
                return Err(runtime_app_error(&PiRuntimeError::ScopeReadOnly));
            }
        };
        self.database()?.begin_model_switch(
            &prepared.settings.id,
            scope,
            &prepared.settings.target_path,
            &prepared.settings.backup_path,
            &prepared.settings.old_revision,
            &prepared.settings.new_revision,
            &prepared.provider,
            &prepared.model_id,
        )?;

        match self.runtime.commit_model_switch(&prepared) {
            Ok(mut inventory) => {
                self.database()?
                    .set_config_operation_status(&prepared.settings.id, "committed")?;
                self.attach_managed_profiles(&mut inventory)?;
                Ok(SwitchModelResultDto {
                    operation_id: prepared.settings.id,
                    inventory,
                })
            }
            Err(failure) => {
                let status = if failure.recovery_required {
                    "recovery_required"
                } else {
                    "rolled_back"
                };
                self.database()?
                    .set_config_operation_status(&prepared.settings.id, status)?;
                Err(runtime_app_error(&failure.error))
            }
        }
    }

    /// Change Pi's scoped default thinking level through the recoverable mutation protocol.
    ///
    /// # Errors
    ///
    /// Returns a stable application error when validation, persistence, replacement,
    /// verification, or rollback fails.
    pub fn set_thinking_level(
        &self,
        input: &SetThinkingLevelInputDto,
    ) -> Result<SetThinkingLevelResultDto, AppError> {
        self.ensure_mutations_available()?;
        let prepared = self
            .runtime
            .prepare_thinking_level_update(input)
            .map_err(|error| runtime_app_error(&error))?;
        let scope = match prepared.settings.scope {
            Scope::Global => "global",
            Scope::Project => "project",
            Scope::Unavailable => {
                return Err(runtime_app_error(&PiRuntimeError::ScopeReadOnly));
            }
        };
        let operation = NewConfigOperation {
            id: &prepared.settings.id,
            kind: "thinking_level_update",
            scope,
            target_path: &prepared.settings.target_path,
            backup_path: &prepared.settings.backup_path,
            old_sha256: &prepared.settings.old_revision,
            new_sha256: &prepared.settings.new_revision,
            provider: None,
            model_id: None,
            profile_id: None,
            secret_ref_id: None,
        };
        self.database()?.begin_config_operation(&operation)?;

        match self.runtime.commit_thinking_level_update(&prepared) {
            Ok(mut inventory) => {
                self.database()?
                    .set_config_operation_status(&prepared.settings.id, "committed")?;
                self.attach_managed_profiles(&mut inventory)?;
                Ok(SetThinkingLevelResultDto {
                    operation_id: prepared.settings.id,
                    inventory,
                })
            }
            Err(failure) => {
                self.database()?.set_config_operation_status(
                    &prepared.settings.id,
                    if failure.recovery_required {
                        "recovery_required"
                    } else {
                        "rolled_back"
                    },
                )?;
                Err(runtime_app_error(&failure.error))
            }
        }
    }

    /// Create or update a Pi Switch-owned provider/model profile recoverably.
    ///
    /// # Errors
    ///
    /// Returns a stable application error when validation, secure storage,
    /// journaling, Pi mutation, verification, or rollback fails.
    pub fn upsert_model_profile(
        &self,
        input: &UpsertModelProfileInputDto,
    ) -> Result<ModelProfileMutationResultDto, AppError> {
        self.ensure_mutations_available()?;
        let (existing, target) = self.profile_upsert_records(input)?;
        let existing_identity = existing.as_ref().map(managed_identity);
        let target_identity = managed_identity(&target);
        let prepared = self
            .runtime
            .prepare_profile_upsert(existing_identity.as_ref(), &target_identity, input)
            .map_err(|error| runtime_app_error(&error))?;

        let wrote_new_secret = self.store_profile_secret(input, &target)?;
        if let Err(error) = self.begin_profile_upsert_operation(&prepared) {
            if wrote_new_secret {
                self.cleanup_secret(&target.secret_ref_id);
            }
            return Err(error);
        }

        if let Err(failure) = self.runtime.commit_profile_mutation(&prepared) {
            let status = if failure.recovery_required {
                "recovery_required"
            } else {
                "rolled_back"
            };
            self.database()?
                .set_config_operation_status(&prepared.id, status)?;
            if wrote_new_secret && !failure.recovery_required {
                self.cleanup_secret(&target.secret_ref_id);
            }
            return Err(runtime_app_error(&failure.error));
        }

        self.persist_profile_upsert(existing.as_ref(), &target, &prepared, wrote_new_secret)?;

        Ok(ModelProfileMutationResultDto {
            operation_id: prepared.id,
            inventory: self.model_inventory()?,
        })
    }

    /// Delete an inactive managed profile and its credential recoverably.
    ///
    /// # Errors
    ///
    /// Returns a stable error when the profile is active, stale, externally
    /// changed, or cannot be removed safely.
    pub fn delete_model_profile(
        &self,
        input: &DeleteModelProfileInputDto,
    ) -> Result<ModelProfileMutationResultDto, AppError> {
        self.ensure_mutations_available()?;
        let profile = self
            .database()?
            .model_profile(&input.profile_id)?
            .ok_or_else(|| runtime_app_error(&PiRuntimeError::ProfileMissing))?;
        let prepared = self
            .runtime
            .prepare_profile_delete(&managed_identity(&profile), input)
            .map_err(|error| runtime_app_error(&error))?;
        let operation = NewConfigOperation {
            id: &prepared.id,
            kind: "profile_delete",
            scope: "global",
            target_path: &prepared.target_path,
            backup_path: &prepared.backup_path,
            old_sha256: &prepared.old_revision,
            new_sha256: &prepared.new_revision,
            provider: Some(&prepared.provider),
            model_id: Some(&prepared.model_id),
            profile_id: Some(&prepared.profile_id),
            secret_ref_id: Some(&prepared.secret_ref_id),
        };
        self.database()?.begin_config_operation(&operation)?;

        if let Err(failure) = self.runtime.commit_profile_mutation(&prepared) {
            self.database()?.set_config_operation_status(
                &prepared.id,
                if failure.recovery_required {
                    "recovery_required"
                } else {
                    "rolled_back"
                },
            )?;
            return Err(runtime_app_error(&failure.error));
        }
        if let Err(error) = self.database()?.delete_model_profile(&profile) {
            let recovery_required = self.runtime.rollback_profile_mutation(&prepared).is_err();
            self.database()?.set_config_operation_status(
                &prepared.id,
                if recovery_required {
                    "recovery_required"
                } else {
                    "rolled_back"
                },
            )?;
            if recovery_required {
                return Err(runtime_app_error(&PiRuntimeError::RecoveryRequired));
            }
            return Err(AppError::from(error));
        }
        self.database()?
            .set_config_operation_status(&prepared.id, "committed")?;
        if self.secrets.delete(&profile.secret_ref_id).is_ok() {
            self.database()?.delete_secret_ref(&profile.secret_ref_id)?;
        } else {
            tracing::warn!(
                code = "secret.cleanup_deferred",
                "a deleted profile credential could not be removed"
            );
        }

        Ok(ModelProfileMutationResultDto {
            operation_id: prepared.id,
            inventory: self.model_inventory()?,
        })
    }

    /// Reorder the complete set of managed profiles.
    ///
    /// # Errors
    ///
    /// Returns a validation/database error when the list is incomplete or invalid.
    pub fn reorder_model_profiles(
        &self,
        input: &ReorderModelProfilesInputDto,
    ) -> Result<ModelInventoryDto, AppError> {
        let existing = self.database()?.model_profiles()?;
        let mut expected: Vec<_> = existing.iter().map(|profile| profile.id.as_str()).collect();
        let mut requested: Vec<_> = input.profile_ids.iter().map(String::as_str).collect();
        expected.sort_unstable();
        requested.sort_unstable();
        if requested != expected || input.profile_ids.len() > 1_000 {
            return Err(AppError::validation(
                "profile.order_invalid",
                "Reload the profiles before changing their order.",
                "profileIds",
            ));
        }
        self.database()?
            .reorder_model_profiles(&input.profile_ids)?;
        self.model_inventory()
    }

    fn profile_upsert_records(
        &self,
        input: &UpsertModelProfileInputDto,
    ) -> Result<(Option<ModelProfileRecord>, ModelProfileRecord), AppError> {
        let existing = match input.profile_id.as_deref() {
            Some(id) => {
                if uuid::Uuid::parse_str(id).is_err() {
                    return Err(runtime_app_error(&PiRuntimeError::ProfileMissing));
                }
                Some(
                    self.database()?
                        .model_profile(id)?
                        .ok_or_else(|| runtime_app_error(&PiRuntimeError::ProfileMissing))?,
                )
            }
            None => None,
        };
        let profile_id = existing.as_ref().map_or_else(
            || uuid::Uuid::new_v4().to_string(),
            |record| record.id.clone(),
        );
        let secret_ref_id = if input.credential.is_some() || existing.is_none() {
            uuid::Uuid::new_v4().to_string()
        } else {
            existing
                .as_ref()
                .map(|record| record.secret_ref_id.clone())
                .ok_or_else(|| runtime_app_error(&PiRuntimeError::ProfileMissing))?
        };
        let sort_order = if let Some(existing) = &existing {
            existing.sort_order
        } else {
            self.database()?.next_model_profile_order()?
        };
        let target = ModelProfileRecord {
            id: profile_id,
            provider: input.provider.clone(),
            model_id: input.model_id.clone(),
            secret_ref_id,
            sort_order,
            secret_present: true,
        };
        Ok((existing, target))
    }

    fn store_profile_secret(
        &self,
        input: &UpsertModelProfileInputDto,
        target: &ModelProfileRecord,
    ) -> Result<bool, AppError> {
        let Some(credential) = input.credential.as_deref() else {
            return Ok(false);
        };
        self.secrets
            .put(
                &target.secret_ref_id,
                SecretValue::new(credential.to_owned()),
            )
            .map_err(|error| runtime_app_error(&PiRuntimeError::Platform(error)))?;
        Ok(true)
    }

    fn begin_profile_upsert_operation(
        &self,
        prepared: &PreparedProfileMutation,
    ) -> Result<(), AppError> {
        let operation = NewConfigOperation {
            id: &prepared.id,
            kind: "profile_upsert",
            scope: "global",
            target_path: &prepared.target_path,
            backup_path: &prepared.backup_path,
            old_sha256: &prepared.old_revision,
            new_sha256: &prepared.new_revision,
            provider: Some(&prepared.provider),
            model_id: Some(&prepared.model_id),
            profile_id: Some(&prepared.profile_id),
            secret_ref_id: Some(&prepared.secret_ref_id),
        };
        self.database()?.begin_config_operation(&operation)?;
        Ok(())
    }

    fn persist_profile_upsert(
        &self,
        existing: Option<&ModelProfileRecord>,
        target: &ModelProfileRecord,
        prepared: &PreparedProfileMutation,
        wrote_new_secret: bool,
    ) -> Result<(), AppError> {
        let label = format!("{} / {}", target.provider, target.model_id);
        let old_secret_ref = existing.map(|record| record.secret_ref_id.as_str());
        if let Err(error) = self
            .database()?
            .save_model_profile(target, &label, old_secret_ref)
        {
            let recovery_required = self.runtime.rollback_profile_mutation(prepared).is_err();
            self.database()?.set_config_operation_status(
                &prepared.id,
                if recovery_required {
                    "recovery_required"
                } else {
                    "rolled_back"
                },
            )?;
            if wrote_new_secret && !recovery_required {
                self.cleanup_secret(&target.secret_ref_id);
            }
            if recovery_required {
                return Err(runtime_app_error(&PiRuntimeError::RecoveryRequired));
            }
            return Err(AppError::from(error));
        }
        self.database()?
            .set_config_operation_status(&prepared.id, "committed")?;

        if let Some(old_secret_ref) = old_secret_ref.filter(|old| *old != target.secret_ref_id) {
            if self.secrets.delete(old_secret_ref).is_ok() {
                self.database()?.delete_secret_ref(old_secret_ref)?;
            } else {
                tracing::warn!(
                    code = "secret.cleanup_deferred",
                    "an obsolete credential could not be removed"
                );
            }
        }
        Ok(())
    }

    fn ensure_mutations_available(&self) -> Result<(), AppError> {
        if self.database()?.has_unfinished_config_operation()? {
            Err(runtime_app_error(&PiRuntimeError::RecoveryRequired))
        } else {
            Ok(())
        }
    }

    fn cleanup_secret(&self, id: &str) {
        if self.secrets.delete(id).is_err() {
            tracing::warn!(
                code = "secret.cleanup_deferred",
                "a staged credential could not be removed"
            );
        }
    }

    /// Lock the database long enough to prove it remains available to commands.
    ///
    /// # Errors
    ///
    /// Returns a stable internal error when another thread poisoned the lock.
    pub fn database(&self) -> Result<MutexGuard<'_, Database>, AppError> {
        self.database.lock().map_err(|_| {
            AppError::diagnostic(
                "database.lock_unavailable",
                "Local application data is temporarily unavailable.",
                false,
                "database mutex was poisoned",
            )
        })
    }
}

fn managed_identity(record: &ModelProfileRecord) -> ManagedProfileIdentity {
    ManagedProfileIdentity {
        id: record.id.clone(),
        provider: record.provider.clone(),
        model_id: record.model_id.clone(),
        secret_ref_id: record.secret_ref_id.clone(),
        sort_order: record.sort_order,
        secret_present: record.secret_present,
    }
}

fn runtime_app_error(error: &PiRuntimeError) -> AppError {
    if let Some(field) = error.field() {
        return AppError::validation(error.code(), error.safe_message(), field);
    }
    match error {
        PiRuntimeError::ExternalChange
        | PiRuntimeError::ModelUnavailable
        | PiRuntimeError::ScopeReadOnly
        | PiRuntimeError::RecoveryRequired
        | PiRuntimeError::ProfileConflict
        | PiRuntimeError::ProfileOutOfSync
        | PiRuntimeError::ProfileActive
        | PiRuntimeError::ProfileMissing
        | PiRuntimeError::SecretBrokerUnavailable => {
            AppError::safe(error.code(), error.safe_message(), error.retryable())
        }
        _ => AppError::diagnostic(
            error.code(),
            error.safe_message(),
            error.retryable(),
            &error.to_string(),
        ),
    }
}

const fn current_environment() -> AppEnvironment {
    if cfg!(test) {
        AppEnvironment::Test
    } else if cfg!(debug_assertions) {
        AppEnvironment::Development
    } else {
        AppEnvironment::Production
    }
}
