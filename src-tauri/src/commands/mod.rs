mod bootstrap;
mod models;

pub use bootstrap::get_app_bootstrap;
pub use models::{
    delete_model_profile, get_model_inventory, refresh_model_inventory, reorder_model_profiles,
    set_thinking_level, switch_model, upsert_model_profile,
};

use crate::contracts::{AppError, AppErrorDto};

/// Run one blocking application operation off the main thread.
///
/// # Errors
///
/// Returns the operation's own redacted error, or a stable worker error when
/// the blocking task cannot be joined.
async fn run_blocking<T, F>(operation: F) -> Result<T, AppErrorDto>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, AppErrorDto> + Send + 'static,
{
    match tauri::async_runtime::spawn_blocking(operation).await {
        Ok(result) => result,
        Err(error) => Err(AppErrorDto::from(AppError::diagnostic(
            "app.worker_failed",
            "The desktop operation could not be completed.",
            true,
            &error.to_string(),
        ))),
    }
}
