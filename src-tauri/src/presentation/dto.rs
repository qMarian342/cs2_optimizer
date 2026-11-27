use cs2opt_core::application::ModuleStatus;
use cs2opt_core::domain::{HardwareReport, OptimizationSettings, VideoPreset};
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub hardware: HardwareReport,
    pub modules: Vec<ModuleStatus>,
    pub suggested_fps_max: u32,
    pub last_settings: OptimizationSettings,
    pub backup_path: String,
    pub data_dir: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CustomRequest {
    pub selected_modules: Vec<String>,
    pub fps_max: u32,
    /// Physical core indices (from `HardwareReport.cpu.cores[].index`).
    pub affinity_cores: Vec<u32>,
    pub video_preset: VideoPreset,
    pub create_restore_point: bool,
}
