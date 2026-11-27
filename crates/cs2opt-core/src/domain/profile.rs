use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileType {
    /// Competitive performance, keeps Windows visuals/animations untouched.
    Basic,
    /// Maximum performance: also disables animations, transparency, bloat services.
    Full,
    /// User-selected modules.
    Custom,
}

/// Which `cs2_video.txt` preset to write.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VideoPreset {
    /// Boost Player Contrast ON, Shadows High, MSAA 2x.
    Competitive,
    /// Boost Player Contrast ON, Particles/Shaders/AO Low, CMAA2.
    MaxFps,
}

/// Everything a module may need to know about the user's choices.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationSettings {
    pub profile: ProfileType,
    /// `fps_max` for autoexec. 0 = uncapped.
    pub fps_max: u32,
    /// Affinity mask for cs2.exe (bit = logical processor). None = all cores.
    pub affinity_mask: Option<u64>,
    pub video_preset: VideoPreset,
    /// Modules chosen in Custom mode.
    pub selected_modules: BTreeSet<String>,
    /// Try to create a Windows System Restore point before the first change.
    pub create_restore_point: bool,
}

impl OptimizationSettings {
    pub fn for_profile(profile: ProfileType, fps_max: u32) -> Self {
        Self {
            profile,
            fps_max,
            affinity_mask: None,
            video_preset: match profile {
                ProfileType::Full => VideoPreset::MaxFps,
                _ => VideoPreset::Competitive,
            },
            selected_modules: BTreeSet::new(),
            create_restore_point: true,
        }
    }
}
