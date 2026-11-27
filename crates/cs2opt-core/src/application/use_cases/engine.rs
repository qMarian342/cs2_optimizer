//! The single code path through which every change happens:
//! check → backup (persisted) → apply → (rollback on failure).

use crate::application::{BackupManager, OperationReport, ResultStatus};
use crate::domain::{ModuleContext, OptError, OptimizationModule};

pub fn apply_module(
    module: &dyn OptimizationModule,
    ctx: &ModuleContext,
    backups: &BackupManager,
    report: &mut OperationReport,
) {
    let (id, name) = (module.id(), module.name());

    match module.check(ctx) {
        Ok(()) => {}
        Err(OptError::NotApplicable(m)) => {
            report.push(id, name, ResultStatus::Skipped, Some(m));
            return;
        }
        Err(e) => {
            report.push(id, name, ResultStatus::Failed, Some(e.to_string()));
            return;
        }
    }

    if let Ok(true) = module.is_applied(ctx) {
        // Make sure a backup exists even for things that were already in the
        // desired state, so "Restore" is always complete and predictable.
        if let Ok(entries) = module.backup(ctx) {
            if backups.has(id) {
                let _ = backups.merge(id, entries);
            } else {
                let _ = backups.record(id, name, entries);
            }
        }
        report.push(id, name, ResultStatus::AlreadyApplied, None);
        return;
    }

    // 1) Backup – must be on disk before any change.
    let entries = if backups.has(id) {
        // Re-apply: keep the original backup, only add entries for new targets.
        let fresh = module.backup(ctx).unwrap_or_default();
        match backups.merge(id, fresh) {
            Ok(e) => e,
            Err(e) => {
                report.push(id, name, ResultStatus::Failed, Some(format!("could not update backup, nothing changed: {e}")));
                return;
            }
        }
    } else {
        let entries = match module.backup(ctx) {
            Ok(e) => e,
            Err(e) => {
                report.push(id, name, ResultStatus::Failed, Some(format!("backup failed, nothing changed: {e}")));
                return;
            }
        };
        if let Err(e) = backups.record(id, name, entries.clone()) {
            report.push(id, name, ResultStatus::Failed, Some(format!("could not save backup, nothing changed: {e}")));
            return;
        }
        entries
    };

    // 2) Apply – roll back immediately on failure.
    match module.apply(ctx) {
        Ok(()) => {
            if module.requires_reboot() {
                report.reboot_required = true;
            }
            report.push(id, name, ResultStatus::Applied, None);
        }
        Err(e) => {
            let rollback = module.revert(ctx, &entries);
            let msg = match rollback {
                Ok(()) => {
                    let _ = backups.remove(id);
                    format!("{e} (rolled back)")
                }
                Err(re) => format!("{e}; rollback also failed: {re} – backup kept, use Restore Defaults"),
            };
            report.push(id, name, ResultStatus::Failed, Some(msg));
        }
    }
}

pub fn revert_module(
    module: &dyn OptimizationModule,
    ctx: &ModuleContext,
    backups: &BackupManager,
    report: &mut OperationReport,
) {
    let (id, name) = (module.id(), module.name());
    let Some(backup) = backups.get(id) else {
        report.push(id, name, ResultStatus::Skipped, Some("no backup – nothing to revert".into()));
        return;
    };
    match module.revert(ctx, &backup.entries) {
        Ok(()) => {
            if module.requires_reboot() {
                report.reboot_required = true;
            }
            match backups.remove(id) {
                Ok(()) => report.push(id, name, ResultStatus::Reverted, None),
                Err(e) => report.push(id, name, ResultStatus::Reverted, Some(format!("reverted, but backup entry not removed: {e}"))),
            }
        }
        Err(e) => report.push(id, name, ResultStatus::Failed, Some(format!("revert failed, backup kept: {e}"))),
    }
}
