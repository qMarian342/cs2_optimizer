//! `autoexec.cfg` – managed block between markers; the user's own lines are kept.

use super::{require_cs2_closed, require_install};
use crate::domain::{BackupEntry, Category, ModuleContext, OptResult, OptimizationModule, ProfileType};
use crate::infrastructure::files::{backup_file, restore_file_entries, write_atomic};
use std::fs;
use std::path::PathBuf;

pub const BEGIN: &str = "// >>> CS2 Optimizer (managed block - edit outside these markers)";
pub const END: &str = "// <<< CS2 Optimizer";

pub fn managed_block(fps_max: u32) -> String {
    format!(
        "{BEGIN}\n\
         engine_low_latency_sleep_after_client_tick \"true\"\n\
         cl_interp_ratio \"1\"\n\
         snd_mixahead \"0.001\"\n\
         fps_max \"{fps_max}\"\n\
         echo \"[CS2 Optimizer] autoexec loaded (fps_max {fps_max})\"\n\
         {END}"
    )
}

/// Insert or replace the managed block, preserving everything else.
pub fn upsert_block(existing: &str, block: &str) -> String {
    let normalized = existing.replace("\r\n", "\n");
    if let (Some(s), Some(e)) = (normalized.find(BEGIN), normalized.find(END)) {
        if e > s {
            let end = e + END.len();
            return format!("{}{}{}", &normalized[..s], block, &normalized[end..]);
        }
    }
    let mut out = normalized.trim_end().to_string();
    if !out.is_empty() {
        out.push_str("\n\n");
    }
    out.push_str(block);
    out.push('\n');
    out
}

pub struct AutoexecModule;

fn path(ctx: &ModuleContext) -> OptResult<PathBuf> {
    Ok(require_install(ctx)?.cfg_dir.join("autoexec.cfg"))
}

impl OptimizationModule for AutoexecModule {
    fn id(&self) -> &'static str {
        "cs2.autoexec"
    }
    fn name(&self) -> &'static str {
        "CS2 autoexec.cfg"
    }
    fn description(&self) -> &'static str {
        "Writes a managed block: engine_low_latency_sleep_after_client_tick true, cl_interp_ratio 1, snd_mixahead 0.001 and your fps_max. Your own autoexec lines are preserved."
    }
    fn category(&self) -> Category {
        Category::Cs2Engine
    }
    fn included_in(&self, _p: ProfileType) -> bool {
        true
    }
    fn check(&self, ctx: &ModuleContext) -> OptResult<()> {
        require_install(ctx)?;
        require_cs2_closed(ctx)
    }
    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let p = path(ctx)?;
        Ok(fs::read_to_string(p)
            .map(|s| s.replace("\r\n", "\n").contains(&managed_block(ctx.settings.fps_max)))
            .unwrap_or(false))
    }
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        Ok(vec![backup_file(&ctx.data_dir, &path(ctx)?)?])
    }
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let p = path(ctx)?;
        let existing = fs::read_to_string(&p).unwrap_or_default();
        let content = upsert_block(&existing, &managed_block(ctx.settings.fps_max));
        write_atomic(&p, &content.replace('\n', "\r\n"))
    }
    fn revert(&self, _ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        restore_file_entries(entries)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upsert_preserves_user_lines() {
        let user = "bind \"mouse4\" \"+voice\"\r\nsensitivity 1.2\r\n";
        let once = upsert_block(user, &managed_block(400));
        assert!(once.contains("bind \"mouse4\""));
        assert!(once.contains("fps_max \"400\""));
        let twice = upsert_block(&once, &managed_block(300));
        assert!(twice.contains("fps_max \"300\"") && !twice.contains("fps_max \"400\""));
        assert_eq!(twice.matches(BEGIN).count(), 1);
    }
}
