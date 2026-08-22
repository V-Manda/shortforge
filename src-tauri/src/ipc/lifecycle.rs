//! Rust-owned lifecycle IPC commands; depends on project state and app shutdown hooks.
//! Must not own worker state, rendering, or direct Python integration.

use crate::{
    core::AppState,
    models::{NewProject, Project},
};
use tauri::State;
#[tauri::command]
pub fn create_project(state: State<AppState>, project: NewProject) -> Result<Project, String> {
    state.db.create_project(&project)
}

#[tauri::command]
pub fn delete_project(state: State<AppState>, id: i64) -> Result<bool, String> {
    state.db.delete_project(id)
}

#[tauri::command]
pub fn shutdown(app: tauri::AppHandle) {
    app.exit(0)
}
