//! Rust-owned generation IPC commands; depends on project state and event dispatch.
//! Must not implement AI, rendering, or timeline computation here.

#[tauri::command]
pub fn build_timeline() {}

#[tauri::command]
pub fn generate_captions() {}

use crate::{
    core::AppState,
    models::{Script, ScriptGenerationResult},
};
use tauri::State;

#[tauri::command]
pub async fn generate_script(
    state: State<'_, AppState>,
    project_id: i64,
) -> Result<ScriptGenerationResult, crate::groq::GroqError> {
    {
        let mut active = state
            .generating_scripts
            .lock()
            .map_err(|_| ipc_error("generation state unavailable"))?;
        if !active.insert(project_id) {
            return Err(crate::groq::GroqError {
                code: "generation_in_progress",
                message: "Script generation is already running for this project.".into(),
                retryable: false,
            });
        }
    }
    let result = generate_script_inner(&state, project_id).await;
    if let Ok(mut active) = state.generating_scripts.lock() {
        active.remove(&project_id);
    }
    result
}

async fn generate_script_inner(
    state: &AppState,
    project_id: i64,
) -> Result<ScriptGenerationResult, crate::groq::GroqError> {
    let project = state
        .db
        .get_project(project_id)
        .map_err(ipc_error)?
        .ok_or_else(|| ipc_error("Project not found."))?;
    let settings = state.config.get().map_err(ipc_error)?;
    let key = crate::config::credential(&settings.credential_name).map_err(|_| {
        crate::groq::GroqError {
            code: "missing_credential",
            message: "No Groq API key is configured. Add one in Settings.".into(),
            retryable: false,
        }
    })?;
    let generated = crate::groq::generate(
        &project.topic,
        project.target_duration,
        &settings.script_model,
        &key,
    )
    .await?;
    let (project, script) = state
        .db
        .persist_script(project_id, &generated)
        .map_err(ipc_error)?;
    Ok(ScriptGenerationResult { project, script })
}

fn ipc_error(message: impl ToString) -> crate::groq::GroqError {
    crate::groq::GroqError {
        code: "application_error",
        message: message.to_string(),
        retryable: false,
    }
}

#[tauri::command]
pub fn get_active_script(
    state: State<AppState>,
    project_id: i64,
) -> Result<Option<Script>, String> {
    state.db.active_script(project_id)
}

#[tauri::command]
pub fn get_script_history(state: State<AppState>, project_id: i64) -> Result<Vec<Script>, String> {
    if state.db.get_project(project_id)?.is_none() {
        return Err("project not found".into());
    }
    state.db.script_history(project_id)
}

#[tauri::command]
pub fn generate_voice() {}

#[tauri::command]
pub fn regenerate_captions() {}

#[tauri::command]
pub fn regenerate_gameplay() {}

#[tauri::command]
pub fn regenerate_music() {}

#[tauri::command]
pub async fn regenerate_script(
    state: State<'_, AppState>,
    project_id: i64,
) -> Result<ScriptGenerationResult, crate::groq::GroqError> {
    generate_script(state, project_id).await
}

#[tauri::command]
pub fn regenerate_voice() {}

#[tauri::command]
pub fn render_project() {}
