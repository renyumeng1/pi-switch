use std::sync::Arc;

use tauri::State;

use crate::{
    app::AppState,
    commands::run_blocking,
    contracts::{AppBootstrapDto, AppErrorDto},
};

/// Read the renderer bootstrap state after verifying the metadata database.
///
/// # Errors
///
/// Returns a redacted application error when the database cannot be opened or
/// its schema metadata cannot be read.
// The IPC error DTO must remain unboxed in the generated renderer contract.
#[allow(clippy::result_large_err)]
#[tauri::command]
#[specta::specta]
pub async fn get_app_bootstrap(
    state: State<'_, Arc<AppState>>,
) -> Result<AppBootstrapDto, AppErrorDto> {
    let state = Arc::clone(state.inner());
    run_blocking(move || {
        let database = state.database().map_err(AppErrorDto::from)?;
        database.schema_version().map_err(AppErrorDto::from)?;
        drop(database);

        state.bootstrap().map_err(AppErrorDto::from)
    })
    .await
}
