import { invoke } from "@tauri-apps/api/core";

export const ipcCommandNames = [
  "build_timeline",
  "clear_logs",
  "create_project",
  "delete_project",
  "generate_captions",
  "generate_script",
  "generate_voice",
  "get_assets",
  "get_active_script",
  "get_logs",
  "get_project",
  "get_projects",
  "get_script_history",
  "get_settings",
  "refresh_assets",
  "regenerate_captions",
  "regenerate_gameplay",
  "regenerate_music",
  "regenerate_script",
  "regenerate_voice",
  "render_project",
  "scan_assets",
  "shutdown",
  "update_project",
  "update_settings",
] as const;

export type IpcCommandName = (typeof ipcCommandNames)[number];

export function invokeShortForge<T>(command: IpcCommandName, args: Record<string, unknown> = {}) {
  return invoke<T>(command, args);
}
