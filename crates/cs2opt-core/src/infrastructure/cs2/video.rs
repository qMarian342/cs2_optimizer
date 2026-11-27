//! Patch `userdata\<id>\730\local\cfg\cs2_video.txt`.
//! Competitive (Basic): Boost Player Contrast ON, Shadows High, MSAA 2x.
//! Max FPS (Full):      Boost Player Contrast ON, Particles/Shaders/AO Low, CMAA2.

use super::{require_cs2_closed, require_install};
use crate::domain::{BackupEntry, Category, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType, VideoPreset};
use crate::infrastructure::files::{backup_file, restore_file_entries, write_atomic};
use crate::infrastructure::steam::video_cfg_paths;
use regex::Regex;
use std::fs;

pub fn preset_values(preset: VideoPreset) -> Vec<(&'static str, &'static str)> {
    let mut v = vec![
        ("r_player_visibility_mode", "1"), // Boost Player Contrast
        ("r_low_latency", "1"),            // NVIDIA Reflex: Enabled
    ];
    match preset {
        VideoPreset::Competitive => v.extend([
            ("videocfg_shadow_quality", "2"), // High
            ("msaa_samples", "2"),            // 2x MSAA
            ("r_csgo_cmaa_enable", "0"),
        ]),
        VideoPreset::MaxFps => v.extend([
            ("videocfg_particle_detail", "0"), // Low
            ("shaderquality", "0"),            // Low
            ("videocfg_ao_detail", "0"),       // Ambient Occlusion off/low
            ("msaa_samples", "0"),
            ("r_csgo_cmaa_enable", "1"), // CMAA2
        ]),
    }
    v
}

/// Set `"setting.<key>" "<value>"` lines; insert missing keys before the final `}`.
pub fn patch(content: &str, values: &[(&str, &str)]) -> OptResult<String> {
    let mut out = content.replace("\r\n", "\n");
    for (key, val) in values {
        let re = Regex::new(&format!(r#"(?m)^(\s*"setting\.{}"\s+")[^"]*(")"#, regex::escape(key))).unwrap();
        if re.is_match(&out) {
            out = re.replace(&out, |c: &regex::Captures| format!("{}{}{}", &c[1], val, &c[2])).into_owned();
        } else {
            let pos = out.rfind('}').ok_or_else(|| OptError::Other("cs2_video.txt: no closing brace".into()))?;
            out.insert_str(pos, &format!("\t\"setting.{key}\"\t\t\"{val}\"\n"));
        }
    }
    Ok(out)
}

pub fn is_patched(content: &str, values: &[(&str, &str)]) -> bool {
    let c = content.replace("\r\n", "\n");
    values.iter().all(|(k, v)| {
        Regex::new(&format!(r#"(?m)^\s*"setting\.{}"\s+"{}""#, regex::escape(k), regex::escape(v)))
            .unwrap()
            .is_match(&c)
    })
}

pub struct VideoConfigModule;

impl OptimizationModule for VideoConfigModule {
    fn id(&self) -> &'static str {
        "cs2.video"
    }
    fn name(&self) -> &'static str {
        "CS2 video settings (cs2_video.txt)"
    }
    fn description(&self) -> &'static str {
        "Basic: Boost Player Contrast ON, Shadows High, MSAA 2x. Full: Particles/Shaders/AO Low + CMAA2. Resolution and other settings are untouched."
    }
    fn category(&self) -> Category {
        Category::Cs2Engine
    }
    fn included_in(&self, _p: ProfileType) -> bool {
        true
    }
    fn check(&self, ctx: &ModuleContext) -> OptResult<()> {
        let install = require_install(ctx)?;
        if video_cfg_paths(install).is_empty() {
            return Err(OptError::NotApplicable("cs2_video.txt not found – launch CS2 once, then retry".into()));
        }
        require_cs2_closed(ctx)
    }
    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let paths = video_cfg_paths(require_install(ctx)?);
        let values = preset_values(ctx.settings.video_preset);
        Ok(!paths.is_empty()
            && paths.iter().all(|p| fs::read_to_string(p).map(|c| is_patched(&c, &values)).unwrap_or(false)))
    }
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        video_cfg_paths(require_install(ctx)?).iter().map(|p| backup_file(&ctx.data_dir, p)).collect()
    }
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let values = preset_values(ctx.settings.video_preset);
        for p in video_cfg_paths(require_install(ctx)?) {
            let patched = patch(&fs::read_to_string(&p)?, &values)?;
            write_atomic(&p, &patched.replace('\n', "\r\n"))?;
        }
        Ok(())
    }
    fn revert(&self, _ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        restore_file_entries(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\"video.cfg\"\r\n{\r\n\t\"Version\"\t\t\"15\"\r\n\t\"setting.msaa_samples\"\t\t\"4\"\r\n\t\"setting.videocfg_shadow_quality\"\t\t\"0\"\r\n\t\"setting.defaultres\"\t\t\"1920\"\r\n}\r\n";

    #[test]
    fn competitive_patch() {
        let v = preset_values(VideoPreset::Competitive);
        let out = patch(SAMPLE, &v).unwrap();
        assert!(out.contains("\"setting.msaa_samples\"\t\t\"2\""));
        assert!(out.contains("\"setting.videocfg_shadow_quality\"\t\t\"2\""));
        assert!(out.contains("\"setting.r_player_visibility_mode\"\t\t\"1\""));
        assert!(out.contains("\"setting.defaultres\"\t\t\"1920\""));
        assert!(out.trim_end().ends_with('}'));
        assert!(is_patched(&out, &v));
        assert!(!is_patched(SAMPLE, &v));
    }

    #[test]
    fn maxfps_patch() {
        let v = preset_values(VideoPreset::MaxFps);
        let out = patch(SAMPLE, &v).unwrap();
        assert!(out.contains("\"setting.r_csgo_cmaa_enable\"\t\t\"1\""));
        assert!(out.contains("\"setting.msaa_samples\"\t\t\"0\""));
        assert!(is_patched(&out, &v));
    }
}
