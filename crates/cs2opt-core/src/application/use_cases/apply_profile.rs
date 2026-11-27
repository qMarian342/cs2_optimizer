use super::engine::apply_module;
use crate::application::{BackupManager, OperationReport};
use crate::domain::{ModuleContext, OptimizationModule, ProfileType};
use std::sync::Arc;

/// Apply every module included in the Basic or Full preset.
pub struct ApplyProfile<'a> {
    pub modules: &'a [Arc<dyn OptimizationModule>],
    pub backups: &'a BackupManager,
}

impl ApplyProfile<'_> {
    pub fn execute(&self, ctx: &ModuleContext, profile: ProfileType) -> OperationReport {
        let mut report = OperationReport::default();
        for m in self.modules.iter().filter(|m| m.included_in(profile)) {
            apply_module(m.as_ref(), ctx, self.backups, &mut report);
        }
        report
    }
}
