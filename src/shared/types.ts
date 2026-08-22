export type Project={id:number;name:string;topic:string;category:string|null;status:string;target_duration:number;current_script_id:number|null;current_render_id:number|null;created_at:string;updated_at:string};
export type Settings={theme:string;script_provider:string;credential_name:string;voice_engine:string;caption_engine:string;asset_directory:string;export_directory:string;default_length:number;max_concurrent_jobs:number;resolution:string;fps:number;script_model:string};
export type SettingsView=Settings&{groq_key_configured:boolean};
export type Script={id:number;project_id:number;provider:string;prompt:string;content:string;summary:string|null;keywords:string[];created_at:string};
export type ScriptGenerationResult={project:Project;script:Script};
