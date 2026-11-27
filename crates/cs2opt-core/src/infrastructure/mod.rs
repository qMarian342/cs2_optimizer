//! Infrastructure layer: every OS-specific detail lives here.

pub mod cpu_topology;
pub mod cs2;
pub mod files;
pub mod hardware_scanner;
pub mod memory_registry;
pub mod modules;
pub mod process;
pub mod runtime;
pub mod shell;
pub mod steam;
pub mod timer;
pub mod vdf;
#[cfg(windows)]
pub mod winreg_store;

use crate::application::{OptimizerService, ServiceDeps};
use crate::domain::{OptResult, RegistryPort};
use std::path::PathBuf;
use std::sync::Arc;

/// `%ProgramData%\CS2Optimizer` (machine-wide, survives app updates/uninstall).
pub fn default_data_dir() -> PathBuf {
    std::env::var_os("ProgramData")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("CS2Optimizer")
}

/// Real registry on Windows; in-memory fake elsewhere (dev/test only).
pub fn system_registry() -> Arc<dyn RegistryPort> {
    #[cfg(windows)]
    {
        Arc::new(winreg_store::WinRegistry)
    }
    #[cfg(not(windows))]
    {
        Arc::new(memory_registry::InMemoryRegistry::default())
    }
}

/// Composition root: wire concrete adapters + module catalog into the service.
pub fn build_service(data_dir: PathBuf) -> OptResult<OptimizerService> {
    let registry = system_registry();
    let runner: Arc<dyn crate::domain::CommandRunner> = Arc::new(shell::SystemCommandRunner);
    let scanner = Arc::new(hardware_scanner::WindowsHardwareScanner::new(registry.clone(), runner.clone()));
    OptimizerService::new(ServiceDeps {
        registry,
        runner,
        scanner,
        modules: modules::catalog(),
        data_dir,
        is_process_running: Arc::new(process::is_running),
    })
}
