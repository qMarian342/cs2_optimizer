//! Application layer: orchestration and the safety rules.

pub mod backup_manager;
pub mod report;
pub mod service;
pub mod use_cases;

pub use backup_manager::BackupManager;
pub use report::{ModuleResult, ModuleStatus, OperationReport, ResultStatus};
pub use service::{OptimizerService, ServiceDeps};
