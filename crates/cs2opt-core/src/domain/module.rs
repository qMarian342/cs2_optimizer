use super::backup::BackupEntry;
use super::error::OptResult;
use super::hardware::HardwareReport;
use super::ports::{CommandRunner, RegistryPort};
use super::profile::{OptimizationSettings, ProfileType};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    PowerCpu,
    GraphicsLatency,
    VisualsBloat,
    Network,
    GpuDriver,
    Cs2Engine,
}

impl Category {
    pub fn label(&self) -> &'static str {
        match self {
            Category::PowerCpu => "Windows Power & CPU",
            Category::GraphicsLatency => "Windows Graphics & Latency",
            Category::VisualsBloat => "Windows Visuals & Bloat",
            Category::Network => "Network Stack",
            Category::GpuDriver => "GPU Driver",
            Category::Cs2Engine => "CS2 Engine",
        }
    }
}

/// Static description used by the UI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleInfo {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: Category,
    pub category_label: String,
    pub in_basic: bool,
    pub in_full: bool,
    pub requires_reboot: bool,
}

/// Everything a module receives. Modules never reach the OS except through
/// the ports in here (plus plain file I/O on paths found in `hardware.cs2`).
#[derive(Clone)]
pub struct ModuleContext {
    pub registry: Arc<dyn RegistryPort>,
    pub runner: Arc<dyn CommandRunner>,
    pub hardware: HardwareReport,
    pub settings: OptimizationSettings,
    /// App data dir (`%ProgramData%\CS2Optimizer`) – file backups and runtime.json live here.
    pub data_dir: PathBuf,
    /// Returns true when a process with this exe name is running.
    pub is_process_running: Arc<dyn Fn(&str) -> bool + Send + Sync>,
}

/// One reversible optimization.
///
/// Contract enforced by the application layer:
/// 1. `backup()` is called and persisted **before** the first `apply()`.
/// 2. `backup()` must only *read* system state.
/// 3. `revert()` receives exactly the entries `backup()` produced.
pub trait OptimizationModule: Send + Sync {
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str;
    fn category(&self) -> Category;
    fn requires_reboot(&self) -> bool {
        false
    }
    /// Whether the preset profile includes this module.
    fn included_in(&self, profile: ProfileType) -> bool;

    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool>;
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>>;
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()>;
    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()>;

    /// Optional pre-flight check (e.g. "close CS2 first", "needs ≥16 GB RAM").
    /// Return `Err(NotApplicable)` to skip, `Err(Precondition)` to fail safely.
    fn check(&self, _ctx: &ModuleContext) -> OptResult<()> {
        Ok(())
    }

    fn info(&self) -> ModuleInfo {
        ModuleInfo {
            id: self.id().to_string(),
            name: self.name().to_string(),
            description: self.description().to_string(),
            category: self.category(),
            category_label: self.category().label().to_string(),
            in_basic: self.included_in(ProfileType::Basic),
            in_full: self.included_in(ProfileType::Full),
            requires_reboot: self.requires_reboot(),
        }
    }
}
