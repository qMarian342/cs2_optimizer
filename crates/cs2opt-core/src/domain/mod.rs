//! Domain layer: no I/O, no Windows APIs. Only models, traits and ports.

pub mod backup;
pub mod error;
pub mod hardware;
pub mod module;
pub mod ports;
pub mod profile;

pub use backup::{BackupEntry, BackupStore, ModuleBackup, RegValueData};
pub use error::{OptError, OptResult};
pub use hardware::{
    CpuCore, CpuTopology, Cs2Install, GpuInfo, GpuVendor, HardwareReport, RamInfo, RebarStatus,
    XmpStatus,
};
pub use module::{Category, ModuleContext, ModuleInfo, OptimizationModule};
pub use ports::{CommandOutput, CommandRunner, HardwareScanner, Hive, RegistryPort};
pub use profile::{OptimizationSettings, ProfileType, VideoPreset};
