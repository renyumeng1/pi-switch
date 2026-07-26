pub mod app;
pub mod commands;
pub mod contracts;
pub mod domains;
pub mod infrastructure;

use std::path::Path;

use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{Builder, collect_commands};

use crate::{
    app::AppState,
    commands::{
        delete_model_profile, get_app_bootstrap, get_model_inventory, refresh_model_inventory,
        reorder_model_profiles, set_thinking_level, switch_model, upsert_model_profile,
    },
    contracts::OperationStateDto,
};

#[must_use]
pub fn binding_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            get_app_bootstrap,
            get_model_inventory,
            refresh_model_inventory,
            switch_model,
            set_thinking_level,
            upsert_model_profile,
            delete_model_profile,
            reorder_model_profiles
        ])
        .typ::<OperationStateDto>()
}

/// Export the renderer's only production command surface from Rust-owned types.
///
/// # Errors
///
/// Returns the exporter error when the output cannot be rendered or written.
pub fn export_bindings(path: impl AsRef<Path>) -> Result<(), specta_typescript::ExportError> {
    binding_builder().export(Typescript::default(), path)
}

/// Run the Tauri desktop application until its event loop exits.
///
/// # Panics
///
/// Panics when Tauri cannot initialize or run the desktop event loop. This is a
/// fatal process-level failure and cannot be recovered inside the renderer.
pub fn run() {
    infrastructure::observability::init_tracing();

    let specta_builder = binding_builder();
    let invoke_handler = specta_builder.invoke_handler();

    tauri::Builder::default()
        .invoke_handler(invoke_handler)
        .setup(move |app| {
            specta_builder.mount_events(app);

            let app_data_dir = app.path().app_data_dir()?;
            app.manage(std::sync::Arc::new(AppState::initialize(&app_data_dir)?));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("failed to run Pi Switch");
}
