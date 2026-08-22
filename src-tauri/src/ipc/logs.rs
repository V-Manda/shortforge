//! Rust-owned log IPC commands; depends on the Rust event and storage layers.
//! Must not implement logging sinks or worker behavior here.

#[tauri::command]
pub fn clear_logs() {}

#[tauri::command]
pub fn get_logs() {}
