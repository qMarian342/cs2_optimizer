//! Disable memory compression (MMAgent) on systems with ≥ 16 GB RAM.

use crate::domain::{BackupEntry, Category, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType};
use crate::infrastructure::shell::ps_ok;

pub struct MemoryCompressionModule;

/// WMI reports usable capacity; 16 GB kits show as exactly 16.0, but allow a little slack.
const MIN_RAM_GB: f64 = 15.5;

fn compression_enabled(ctx: &ModuleContext) -> OptResult<bool> {
    let out = ps_ok(ctx.runner.as_ref(), "(Get-MMAgent).MemoryCompression")?;
    match out.stdout.trim().to_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        other => Err(OptError::command("Get-MMAgent", format!("unexpected output `{other}`"))),
    }
}

impl OptimizationModule for MemoryCompressionModule {
    fn id(&self) -> &'static str {
        "mem.compression"
    }
    fn name(&self) -> &'static str {
        "Disable memory compression (≥16 GB RAM)"
    }
    fn description(&self) -> &'static str {
        "Disable-MMAgent -MemoryCompression. Saves CPU time spent compressing pages; only offered with 16 GB or more. Reboot required."
    }
    fn category(&self) -> Category {
        Category::GraphicsLatency
    }
    fn requires_reboot(&self) -> bool {
        true
    }
    fn included_in(&self, _p: ProfileType) -> bool {
        true
    }
    fn check(&self, ctx: &ModuleContext) -> OptResult<()> {
        let gb = ctx.hardware.total_ram_gb();
        if gb < MIN_RAM_GB {
            return Err(OptError::NotApplicable(format!("{gb:.1} GB RAM detected; needs 16 GB or more")));
        }
        Ok(())
    }
    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        Ok(!compression_enabled(ctx)?)
    }
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        Ok(vec![BackupEntry::MemoryCompression { enabled: compression_enabled(ctx)? }])
    }
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        ps_ok(ctx.runner.as_ref(), "Disable-MMAgent -MemoryCompression -ErrorAction Stop")?;
        Ok(())
    }
    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        let was_enabled = entries.iter().any(|e| matches!(e, BackupEntry::MemoryCompression { enabled: true }));
        if was_enabled {
            ps_ok(ctx.runner.as_ref(), "Enable-MMAgent -MemoryCompression -ErrorAction Stop")?;
        }
        Ok(())
    }
}
