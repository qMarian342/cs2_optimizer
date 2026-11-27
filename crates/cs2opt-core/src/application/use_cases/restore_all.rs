use super::engine::revert_module;
use crate::application::{BackupManager, OperationReport, ResultStatus};
use crate::domain::{ModuleContext, OptimizationModule};
use std::sync::Arc;

/// Revert every backed-up module, newest first.
pub struct RestoreAll<'a> {
    pub modules: &'a [Arc<dyn OptimizationModule>],
    pub backups: &'a BackupManager,
}

impl RestoreAll<'_> {
    pub fn execute(&self, ctx: &ModuleContext) -> OperationReport {
        let mut report = OperationReport::default();
        for backup in self.backups.restore_order() {
            match self.modules.iter().find(|m| m.id() == backup.module_id) {
                Some(m) => revert_module(m.as_ref(), ctx, self.backups, &mut report),
                None => report.push(
                    &backup.module_id,
                    &backup.module_name,
                    ResultStatus::Failed,
                    Some("module no longer exists in this version; backup kept in backup.json".into()),
                ),
            }
        }
        if report.results.is_empty() {
            report.push("restore", "Restore Defaults", ResultStatus::Skipped, Some("Nothing to restore – no changes recorded.".into()));
        }
        report
    }
}
