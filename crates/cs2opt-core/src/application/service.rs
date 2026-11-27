//! Facade used by the presentation layer. Owns the BackupManager, the module
//! catalog, the cached hardware report and an operation lock so two operations
//! can never run at the same time.

use super::use_cases::{ApplyCustom, ApplyProfile, RestoreAll, ScanSystem};
use super::{BackupManager, ModuleStatus, OperationReport, ResultStatus};
use crate::domain::{
    CommandRunner, HardwareReport, HardwareScanner, ModuleContext, OptError, OptResult,
    OptimizationModule, OptimizationSettings, ProfileType, RegistryPort,
};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub struct ServiceDeps {
    pub registry: Arc<dyn RegistryPort>,
    pub runner: Arc<dyn CommandRunner>,
    pub scanner: Arc<dyn HardwareScanner>,
    pub modules: Vec<Arc<dyn OptimizationModule>>,
    pub data_dir: PathBuf,
    pub is_process_running: Arc<dyn Fn(&str) -> bool + Send + Sync>,
}

pub struct OptimizerService {
    deps: ServiceDeps,
    backups: BackupManager,
    hardware: Mutex<Option<HardwareReport>>,
    settings: Mutex<OptimizationSettings>,
    op_lock: Mutex<()>,
}

const SETTINGS_FILE: &str = "settings.json";

impl OptimizerService {
    pub fn new(deps: ServiceDeps) -> OptResult<Self> {
        let backups = BackupManager::open(&deps.data_dir)?;
        let settings = fs::read_to_string(deps.data_dir.join(SETTINGS_FILE))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| OptimizationSettings::for_profile(ProfileType::Basic, 0));
        Ok(Self {
            deps,
            backups,
            hardware: Mutex::new(None),
            settings: Mutex::new(settings),
            op_lock: Mutex::new(()),
        })
    }

    pub fn data_dir(&self) -> &PathBuf {
        &self.deps.data_dir
    }

    pub fn backup_path(&self) -> String {
        self.backups.path().display().to_string()
    }

    pub fn last_settings(&self) -> OptimizationSettings {
        self.settings.lock().unwrap().clone()
    }

    /// ScanSystem use case (re-scans and refreshes the cache).
    pub fn scan(&self) -> HardwareReport {
        let report = ScanSystem { scanner: self.deps.scanner.as_ref() }.execute();
        *self.hardware.lock().unwrap() = Some(report.clone());
        report
    }

    pub fn hardware(&self) -> HardwareReport {
        if let Some(h) = self.hardware.lock().unwrap().clone() {
            return h;
        }
        self.scan()
    }

    /// Suggested `fps_max`: 2× refresh rate, clamped to 200–500. 0 (uncapped) if unknown.
    pub fn suggested_fps_max(&self) -> u32 {
        self.hardware()
            .gpu
            .and_then(|g| g.refresh_rate)
            .filter(|r| *r >= 50)
            .map(|r| (r * 2).clamp(200, 500))
            .unwrap_or(0)
    }

    fn context(&self, settings: OptimizationSettings) -> ModuleContext {
        ModuleContext {
            registry: self.deps.registry.clone(),
            runner: self.deps.runner.clone(),
            hardware: self.hardware(),
            settings,
            data_dir: self.deps.data_dir.clone(),
            is_process_running: self.deps.is_process_running.clone(),
        }
    }

    pub fn module_statuses(&self) -> Vec<ModuleStatus> {
        let ctx = self.context(self.last_settings());
        self.deps
            .modules
            .iter()
            .map(|m| {
                let unavailable_reason = match m.check(&ctx) {
                    Ok(()) => None,
                    Err(OptError::NotApplicable(r)) | Err(OptError::Precondition(r)) => Some(r),
                    Err(e) => Some(e.to_string()),
                };
                ModuleStatus {
                    info: m.info(),
                    applied: m.is_applied(&ctx).unwrap_or(false),
                    has_backup: self.backups.has(m.id()),
                    unavailable_reason,
                }
            })
            .collect()
    }

    fn preflight(&self, ctx: &ModuleContext, report: &mut OperationReport) -> OptResult<()> {
        if !ctx.hardware.is_admin {
            return Err(OptError::Precondition(
                "Not running as Administrator. Restart the app and accept the UAC prompt.".into(),
            ));
        }
        self.backups.ensure_writable()?;
        if ctx.settings.create_restore_point && self.backups.is_empty() {
            let script = "Checkpoint-Computer -Description 'CS2 Optimizer (before changes)' \
                          -RestorePointType MODIFY_SETTINGS -ErrorAction Stop; 'ok'";
            report.restore_point = Some(match self.deps.runner.powershell(script) {
                Ok(o) if o.success() && o.stdout.contains("ok") => "System Restore point created.".into(),
                Ok(o) => format!(
                    "Restore point not created (System Protection off or one was made in the last 24h): {}",
                    o.stderr.lines().next().unwrap_or("").trim()
                ),
                Err(e) => format!("Restore point not created: {e}"),
            });
        }
        Ok(())
    }

    fn finish(&self, settings: &OptimizationSettings, mut report: OperationReport) -> OperationReport {
        *self.settings.lock().unwrap() = settings.clone();
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let _ = fs::write(self.deps.data_dir.join(SETTINGS_FILE), json);
        }
        report.backup_path = self.backup_path();
        report
    }

    fn failed(&self, e: OptError) -> OperationReport {
        let mut r = OperationReport { backup_path: self.backup_path(), ..Default::default() };
        r.push("preflight", "Safety check", ResultStatus::Failed, Some(e.to_string()));
        r
    }

    /// ApplyProfile use case (Basic / Full).
    pub fn apply_profile(&self, profile: ProfileType, fps_max: Option<u32>) -> OperationReport {
        let _guard = self.op_lock.lock().unwrap();
        let fps = fps_max.unwrap_or_else(|| self.suggested_fps_max());
        let settings = OptimizationSettings::for_profile(profile, fps);
        let ctx = self.context(settings.clone());
        let mut report = OperationReport::default();
        if let Err(e) = self.preflight(&ctx, &mut report) {
            return self.failed(e);
        }
        let r = ApplyProfile { modules: &self.deps.modules, backups: &self.backups }.execute(&ctx, profile);
        report.results = r.results;
        report.reboot_required = r.reboot_required;
        self.finish(&settings, report)
    }

    /// ApplyCustom use case.
    pub fn apply_custom(&self, mut settings: OptimizationSettings) -> OperationReport {
        let _guard = self.op_lock.lock().unwrap();
        settings.profile = ProfileType::Custom;
        let ctx = self.context(settings.clone());
        let mut report = OperationReport::default();
        if let Err(e) = self.preflight(&ctx, &mut report) {
            return self.failed(e);
        }
        let r = ApplyCustom { modules: &self.deps.modules, backups: &self.backups }.execute(&ctx);
        report.results = r.results;
        report.reboot_required = r.reboot_required;
        self.finish(&settings, report)
    }

    /// RestoreAll use case.
    pub fn restore_all(&self) -> OperationReport {
        let _guard = self.op_lock.lock().unwrap();
        let ctx = self.context(self.last_settings());
        if !ctx.hardware.is_admin {
            return self.failed(OptError::Precondition("Not running as Administrator.".into()));
        }
        let mut report = RestoreAll { modules: &self.deps.modules, backups: &self.backups }.execute(&ctx);
        report.backup_path = self.backup_path();
        report
    }
}
