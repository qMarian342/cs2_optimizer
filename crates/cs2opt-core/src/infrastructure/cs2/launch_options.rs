//! Steam launch options for CS2 (`userdata\<id>\config\localconfig.vdf`).
//! Adds `-high -threads <physical cores> +exec autoexec`, keeps the user's own options.

use super::require_install;
use crate::domain::{BackupEntry, Category, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType};
use crate::infrastructure::files::{backup_file, restore_file_entries, write_atomic};
use crate::infrastructure::steam::{localconfig_paths, CS2_APPID};
use crate::infrastructure::vdf;
use std::fs;
use std::path::Path;

pub fn desired_tokens(physical_cores: u32) -> Vec<String> {
    let mut t = vec!["-high".to_string()];
    if physical_cores > 0 {
        t.push(format!("-threads {physical_cores}"));
    }
    t.push("+exec autoexec".to_string());
    t
}

/// Merge our options into the user's string. Replaces any existing `-threads N`
/// and `+exec autoexec`; everything else is kept in order.
pub fn merge_options(existing: &str, physical_cores: u32) -> String {
    let words: Vec<&str> = existing.split_whitespace().collect();
    let mut kept: Vec<String> = Vec::new();
    let mut i = 0;
    while i < words.len() {
        let w = words[i];
        let lw = w.to_lowercase();
        if lw == "-threads" || lw == "+exec" && words.get(i + 1).map(|n| n.trim_end_matches(".cfg").eq_ignore_ascii_case("autoexec")).unwrap_or(false) {
            i += 2;
            continue;
        }
        if lw == "-high" {
            i += 1;
            continue;
        }
        kept.push(w.to_string());
        i += 1;
    }
    kept.extend(desired_tokens(physical_cores));
    kept.join(" ")
}

fn app_node(root: &mut vdf::Node) -> OptResult<&mut vdf::Node> {
    let steam = root
        .object_mut("UserLocalConfigStore")?
        .object_mut("Software")?
        .object_mut("Valve")?
        .object_mut("Steam")?;
    // Steam uses "apps" (newer) or "Apps" (older); object_mut is case-insensitive.
    steam.object_mut("apps")?.object_mut(CS2_APPID)
}

fn current_options(path: &Path) -> OptResult<String> {
    let mut root = vdf::parse(&fs::read_to_string(path)?)?;
    Ok(app_node(&mut root)?.get("LaunchOptions").and_then(|n| n.as_str()).unwrap_or("").to_string())
}

pub struct LaunchOptionsModule;

impl OptimizationModule for LaunchOptionsModule {
    fn id(&self) -> &'static str {
        "cs2.launch_options"
    }
    fn name(&self) -> &'static str {
        "CS2 launch options"
    }
    fn description(&self) -> &'static str {
        "Adds -high, -threads <physical cores> and +exec autoexec to CS2's Steam launch options. Your existing options are kept. Steam must be fully closed."
    }
    fn category(&self) -> Category {
        Category::Cs2Engine
    }
    fn included_in(&self, _p: ProfileType) -> bool {
        true
    }
    fn check(&self, ctx: &ModuleContext) -> OptResult<()> {
        let install = require_install(ctx)?;
        if localconfig_paths(install).is_empty() {
            return Err(OptError::NotApplicable("Steam localconfig.vdf not found".into()));
        }
        if (ctx.is_process_running)("steam.exe") {
            return Err(OptError::Precondition("Exit Steam completely first (tray icon → Exit); it overwrites launch options on exit".into()));
        }
        Ok(())
    }
    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let cores = ctx.hardware.physical_cores();
        let paths = localconfig_paths(require_install(ctx)?);
        Ok(!paths.is_empty()
            && paths.iter().all(|p| {
                current_options(p).map(|cur| merge_options(&cur, cores) == cur).unwrap_or(false)
            }))
    }
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        localconfig_paths(require_install(ctx)?).iter().map(|p| backup_file(&ctx.data_dir, p)).collect()
    }
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let cores = ctx.hardware.physical_cores();
        for p in localconfig_paths(require_install(ctx)?) {
            let mut root = vdf::parse(&fs::read_to_string(&p)?)?;
            let app = app_node(&mut root)?;
            let cur = app.get("LaunchOptions").and_then(|n| n.as_str()).unwrap_or("").to_string();
            app.set_value("LaunchOptions", &merge_options(&cur, cores))?;
            write_atomic(&p, &vdf::serialize(&root))?;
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

    #[test]
    fn merge_keeps_user_and_is_idempotent() {
        let a = merge_options("-novid -threads 4 +fps_max 0", 8);
        assert_eq!(a, "-novid +fps_max 0 -high -threads 8 +exec autoexec");
        assert_eq!(merge_options(&a, 8), a);
        assert_eq!(merge_options("", 0), "-high +exec autoexec");
    }
}
