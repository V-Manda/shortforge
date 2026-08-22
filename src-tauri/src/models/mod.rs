use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "PascalCase")]
pub enum ProjectStatus {
    Draft,
    ScriptReady,
    VoiceReady,
    AssetsReady,
    CaptionsReady,
    ReadyToRender,
    Completed,
}

impl ProjectStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Draft => "Draft",
            Self::ScriptReady => "Script Ready",
            Self::VoiceReady => "Voice Ready",
            Self::AssetsReady => "Assets Ready",
            Self::CaptionsReady => "Captions Ready",
            Self::ReadyToRender => "Ready To Render",
            Self::Completed => "Completed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[expect(dead_code, reason = "canonical Phase 2 job contract")]
pub enum JobStatus {
    Queued,
    Running,
    Completed,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[expect(dead_code, reason = "canonical Phase 2 job contract")]
pub enum JobStage {
    #[serde(rename = "Generating Script")]
    GeneratingScript,
    #[serde(rename = "Generating Voice")]
    GeneratingVoice,
    #[serde(rename = "Selecting Assets")]
    SelectingAssets,
    #[serde(rename = "Generating Captions")]
    GeneratingCaptions,
    #[serde(rename = "Building Timeline")]
    BuildingTimeline,
    Rendering,
    Completed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub topic: String,
    pub category: Option<String>,
    pub status: String,
    pub target_duration: i64,
    pub current_script_id: Option<i64>,
    pub current_render_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewProject {
    pub name: String,
    pub topic: String,
    pub category: Option<String>,
    pub target_duration: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[expect(dead_code, reason = "canonical Phase 2 job contract")]
pub struct Job {
    pub id: i64,
    pub project_id: i64,
    pub status: String,
    pub current_stage: Option<String>,
    pub progress: Option<i64>,
    pub error_message: Option<String>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Script {
    pub id: i64,
    pub project_id: i64,
    pub provider: String,
    pub prompt: String,
    pub content: String,
    pub summary: Option<String>,
    pub keywords: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[expect(dead_code, reason = "canonical Phase 2 asset contract")]
pub struct Asset {
    pub id: i64,
    #[serde(rename = "type")]
    pub asset_type: String,
    pub filename: String,
    pub filepath: String,
    pub checksum: String,
    pub duration: Option<f64>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub fps: Option<f64>,
    pub last_used_at: Option<String>,
    pub times_used: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[expect(dead_code, reason = "canonical later-phase logging contract")]
pub struct Log {
    pub id: i64,
    pub level: String,
    pub source: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[expect(dead_code, reason = "canonical later-phase render contract")]
pub struct Render {
    pub id: i64,
    pub project_id: Option<i64>,
    pub filename: String,
    pub filepath: String,
    pub resolution: String,
    pub fps: f64,
    pub duration: f64,
    pub filesize: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Timeline {
    pub project_id: i64,
    pub duration: f64,
    pub resolution: String,
    pub fps: f64,
    pub video: Vec<VideoClip>,
    pub voice: VoiceTrack,
    pub music: MusicTrack,
    pub captions: Vec<Caption>,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VideoClip {
    pub asset_id: i64,
    pub filepath: String,
    pub clip_start: f64,
    pub clip_end: f64,
    pub timeline_start: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct VoiceTrack {
    pub filepath: String,
    pub timeline_start: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MusicTrack {
    pub asset_id: i64,
    pub filepath: String,
    pub volume: f64,
    pub fade_in: f64,
    pub fade_out: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Caption {
    pub text: String,
    pub start: f64,
    pub end: f64,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub script_provider: String,
    pub credential_name: String,
    pub voice_engine: String,
    pub caption_engine: String,
    pub asset_directory: String,
    pub export_directory: String,
    pub default_length: i64,
    pub max_concurrent_jobs: i64,
    pub resolution: String,
    pub fps: f64,
    #[serde(default = "default_script_model")]
    pub script_model: String,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "dark".into(),
            script_provider: "groq".into(),
            credential_name: "groq_api_key".into(),
            voice_engine: "kokoro".into(),
            caption_engine: "faster_whisper".into(),
            asset_directory: String::new(),
            export_directory: String::new(),
            default_length: 60,
            max_concurrent_jobs: 1,
            resolution: "1080x1920".into(),
            fps: 30.0,
            script_model: default_script_model(),
        }
    }
}

fn default_script_model() -> String {
    "llama-3.3-70b-versatile".into()
}

#[derive(Debug, Clone, Serialize)]
pub struct SettingsView {
    #[serde(flatten)]
    pub settings: Settings,
    pub groq_key_configured: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpdateSettingsRequest {
    pub settings: Settings,
    pub groq_api_key: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ScriptGenerationResult {
    pub project: Project,
    pub script: Script,
}
