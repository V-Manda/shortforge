//! Rust-owned settings IPC commands; depends on configuration state only.
//! Must not read Python state or bypass the Rust-owned configuration model.

use crate::{
    core::AppState,
    models::{SettingsView, UpdateSettingsRequest},
};
use tauri::State;
#[tauri::command]
pub fn get_settings(state: State<AppState>) -> Result<SettingsView, String> {
    let settings = state.config.get()?;
    let groq_key_configured = crate::config::credential_configured(&settings.credential_name);
    Ok(SettingsView {
        settings,
        groq_key_configured,
    })
}

#[tauri::command]
pub fn update_settings(
    state: State<AppState>,
    request: UpdateSettingsRequest,
) -> Result<SettingsView, String> {
    if let Some(key) = request.groq_api_key.as_deref() {
        if key.trim().is_empty() {
            return Err("Groq API key cannot be empty".into());
        }
        crate::config::save_credential(&request.settings.credential_name, key.trim())?;
        if !crate::config::credential_configured(&request.settings.credential_name) {
            return Err("Windows Credential Manager did not retain the Groq API key.".into());
        }
    }
    let settings = state.config.update(request.settings)?;
    Ok(SettingsView {
        groq_key_configured: crate::config::credential_configured(&settings.credential_name),
        settings,
    })
}
