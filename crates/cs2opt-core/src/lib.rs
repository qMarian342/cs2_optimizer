//! CS2 Optimizer core.
//!
//! Clean Architecture layout (dependencies point inward only):
//!
//! ```text
//!   presentation (src-tauri)  ->  application  ->  domain
//!                                     ^
//!   infrastructure  ------------------+------------>  domain
//! ```
//!
//! * `domain`: pure models, the `OptimizationModule` trait and the ports
//!   (`RegistryPort`, `CommandRunner`) the modules talk through.
//! * `application`: use cases (`ScanSystem`, `ApplyProfile`, `ApplyCustom`,
//!   `RestoreAll`) and the `BackupManager`.
//! * `infrastructure`: Windows implementations: registry (`winreg`), Win32
//!   (`windows` crate), PowerShell/CLI runner, WMI scanner,
//!   CS2/Steam config files, and every concrete module.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::OptimizerService;
