//! Rust-owned asset IPC commands; depends on asset and project modules.
//! Must not scan files, mutate SQLite, or implement asset business logic here.

#[tauri::command]
pub fn get_assets() {}

#[tauri::command]
pub fn refresh_assets() {}

#[tauri::command]
pub fn scan_assets() {}
