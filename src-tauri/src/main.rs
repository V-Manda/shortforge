//! Rust-owned application entrypoint and Tauri command registration.
//! Depends on the IPC module tree and the Tauri runtime only.
//! Must not contain business logic, database logic, or rendering logic.

mod assets;
mod config;
mod core;
mod db;
mod engines;
mod events;
mod groq;
mod ipc;
mod jobs;
mod models;
mod projects;
mod render;
mod services;
mod timeline;
mod validation;
mod workers;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_local_data_dir()
                .map_err(Box::<dyn std::error::Error>::from)?;
            let state = core::AppState::initialize(data_dir)
                .map_err(|e| Box::<dyn std::error::Error>::from(std::io::Error::other(e)))?;
            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            ipc::assets::get_assets,
            ipc::assets::refresh_assets,
            ipc::assets::scan_assets,
            ipc::generation::build_timeline,
            ipc::generation::generate_captions,
            ipc::generation::generate_script,
            ipc::generation::generate_voice,
            ipc::generation::get_active_script,
            ipc::generation::get_script_history,
            ipc::generation::regenerate_captions,
            ipc::generation::regenerate_gameplay,
            ipc::generation::regenerate_music,
            ipc::generation::regenerate_script,
            ipc::generation::regenerate_voice,
            ipc::generation::render_project,
            ipc::lifecycle::create_project,
            ipc::lifecycle::delete_project,
            ipc::lifecycle::shutdown,
            ipc::logs::clear_logs,
            ipc::logs::get_logs,
            ipc::projects::get_project,
            ipc::projects::get_projects,
            ipc::projects::update_project,
            ipc::settings::get_settings,
            ipc::settings::update_settings
        ])
        .run(tauri::generate_context!())
        .expect("failed to run ShortForge");
}
