//! Rust-owned project IPC commands; depends on project and database layers.
//! Must not expose direct worker access or rendering behavior here.

use crate::{core::AppState, models::Project};
use tauri::State;
#[tauri::command]
pub fn get_project(state: State<AppState>, id: i64) -> Result<Option<Project>, String> {
    state.db.get_project(id)
}

#[tauri::command]
pub fn get_projects(state: State<AppState>) -> Result<Vec<Project>, String> {
    state.db.projects()
}

#[tauri::command]
pub fn update_project() -> Result<(), String> {
    Err("project metadata updates are not defined by the V1 TDS".into())
}
