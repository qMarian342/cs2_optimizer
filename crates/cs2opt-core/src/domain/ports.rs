//! Ports: the only ways modules may touch the operating system.
//! Infrastructure provides the Windows adapters; tests provide in-memory fakes.

use super::backup::RegValueData;
use super::error::OptResult;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Hive {
    #[serde(rename = "HKLM")]
    LocalMachine,
    #[serde(rename = "HKCU")]
    CurrentUser,
}

impl Hive {
    pub fn short(&self) -> &'static str {
        match self {
            Hive::LocalMachine => "HKLM",
            Hive::CurrentUser => "HKCU",
        }
    }
}

pub trait RegistryPort: Send + Sync {
    /// Read a value. `Ok(None)` when the key or value does not exist.
    fn read(&self, hive: Hive, path: &str, name: &str) -> OptResult<Option<RegValueData>>;
    /// Write a value, creating the key chain if needed.
    fn write(&self, hive: Hive, path: &str, name: &str, value: &RegValueData) -> OptResult<()>;
    /// Delete a value. Missing key/value is not an error.
    fn delete_value(&self, hive: Hive, path: &str, name: &str) -> OptResult<()>;
    fn key_exists(&self, hive: Hive, path: &str) -> OptResult<bool>;
    /// Delete a key only if it has no values and no subkeys (used to undo keys we created).
    fn delete_key_if_empty(&self, hive: Hive, path: &str) -> OptResult<()>;
    /// Names of direct subkeys (empty when the key does not exist).
    fn subkeys(&self, hive: Hive, path: &str) -> OptResult<Vec<String>>;
}

#[derive(Debug, Clone, Default)]
pub struct CommandOutput {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CommandOutput {
    pub fn success(&self) -> bool {
        self.code == 0
    }
}

/// Read-only hardware/system inspection (WMI, SMBIOS, Win32 topology, Steam paths).
pub trait HardwareScanner: Send + Sync {
    fn scan(&self) -> super::hardware::HardwareReport;
}

pub trait CommandRunner: Send + Sync {
    /// Run an executable (no shell) and capture its output. Never shows a console window.
    fn run(&self, program: &str, args: &[&str]) -> OptResult<CommandOutput>;
    /// Run a PowerShell script (`-NoProfile -NonInteractive`), UTF-8 output.
    fn powershell(&self, script: &str) -> OptResult<CommandOutput>;
}
