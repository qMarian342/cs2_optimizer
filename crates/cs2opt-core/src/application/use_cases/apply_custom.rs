use super::engine::{apply_module, revert_module};
use crate::application::{BackupManager, OperationReport};
use crate::domain::{ModuleContext, OptimizationModule};
use std::sync::Arc;

/// Custom mode: toggled-on modules are applied, toggled-off modules that we
/// previously changed are reverted to their backed-up original state.
pub struct ApplyCustom<'a> {
    pub modules: &'a [Arc<dyn OptimizationModule>],
    pub backups: &'a BackupManager,
}

impl ApplyCustom<'_> {
    pub fn execute(&self, ctx: &ModuleContext) -> OperationReport {
        let mut report = OperationReport::default();
        let selected = &ctx.settings.selected_modules;

        // Revert de-selected modules first (reverse registration order).
        for m in self.modules.iter().rev() {
            if !selected.contains(m.id()) && self.backups.has(m.id()) {
                revert_module(m.as_ref(), ctx, self.backups, &mut report);
            }
        }
        for m in self.modules.iter() {
            if selected.contains(m.id()) {
                apply_module(m.as_ref(), ctx, self.backups, &mut report);
            }
        }
        report
    }
}
