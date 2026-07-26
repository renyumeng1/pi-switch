use std::sync::Arc;

use tauri::State;

use crate::{
    app::AppState,
    commands::run_blocking,
    contracts::{
        AppErrorDto, DeleteModelProfileInputDto, ModelInventoryDto, ModelProfileMutationResultDto,
        ReorderModelProfilesInputDto, SetThinkingLevelInputDto, SetThinkingLevelResultDto,
        SwitchModelInputDto, SwitchModelResultDto, UpsertModelProfileInputDto,
    },
};

/// Read the current renderer-safe Pi model inventory.
///
/// # Errors
///
/// Returns a redacted application error when Pi/config observation fails.
// The IPC error DTO must remain unboxed in the generated renderer contract.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn get_model_inventory(
    state: State<'_, Arc<AppState>>,
) -> Result<ModelInventoryDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || state.model_inventory().map_err(AppErrorDto::from)).await
}

/// Re-probe the Pi CLI, bypassing cached process results.
///
/// # Errors
///
/// Returns a redacted application error when Pi/config observation fails.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn refresh_model_inventory(
    state: State<'_, Arc<AppState>>,
) -> Result<ModelInventoryDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || state.refresh_model_inventory().map_err(AppErrorDto::from)).await
}

/// Switch the selected global/project Pi default model recoverably.
///
/// # Errors
///
/// Returns a redacted application error when validation, mutation, verification,
/// or rollback fails.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn switch_model(
    input: SwitchModelInputDto,
    state: State<'_, Arc<AppState>>,
) -> Result<SwitchModelResultDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || state.switch_model(&input).map_err(AppErrorDto::from)).await
}

/// Change the selected global/project Pi default thinking level recoverably.
///
/// # Errors
///
/// Returns a redacted application error when validation, mutation, verification,
/// or rollback fails.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn set_thinking_level(
    input: SetThinkingLevelInputDto,
    state: State<'_, Arc<AppState>>,
) -> Result<SetThinkingLevelResultDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || state.set_thinking_level(&input).map_err(AppErrorDto::from)).await
}

/// Create or update a Pi Switch-owned provider/model profile.
///
/// # Errors
///
/// Returns a redacted application error when validation, secure storage, or
/// recoverable configuration mutation fails.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn upsert_model_profile(
    input: UpsertModelProfileInputDto,
    state: State<'_, Arc<AppState>>,
) -> Result<ModelProfileMutationResultDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || {
        state
            .upsert_model_profile(&input)
            .map_err(AppErrorDto::from)
    })
    .await
}

/// Delete an inactive Pi Switch-owned model profile.
///
/// # Errors
///
/// Returns a redacted application error when the profile cannot be removed safely.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn delete_model_profile(
    input: DeleteModelProfileInputDto,
    state: State<'_, Arc<AppState>>,
) -> Result<ModelProfileMutationResultDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || {
        state
            .delete_model_profile(&input)
            .map_err(AppErrorDto::from)
    })
    .await
}

/// Replace the complete display order of managed model profiles.
///
/// # Errors
///
/// Returns a redacted application error when the observed list is stale or invalid.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn reorder_model_profiles(
    input: ReorderModelProfilesInputDto,
    state: State<'_, Arc<AppState>>,
) -> Result<ModelInventoryDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || {
        state
            .reorder_model_profiles(&input)
            .map_err(AppErrorDto::from)
    })
    .await
}
