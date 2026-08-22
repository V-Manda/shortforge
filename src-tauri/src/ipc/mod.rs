//! Rust-owned IPC surface; depends on Tauri command registration and submodules only.
//! Must not hold business logic, SQLite access, or Python worker behavior.

pub mod assets;
pub mod generation;
pub mod lifecycle;
pub mod logs;
pub mod projects;
pub mod settings;
