//! Backup model. Every module records the *original* state of everything it
//! touches as `BackupEntry`s before its first change. The `BackupManager`
//! persists them to `backup.json`.

use super::ports::Hive;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// A registry value with enough fidelity to restore it byte-for-byte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum RegValueData {
    Dword(u32),
    Qword(u64),
    String(String),
    ExpandString(String),
    Binary(Vec<u8>),
    /// Any other type, stored raw (`vtype` = Win32 REG_* constant).
    Raw { vtype: u32, bytes: Vec<u8> },
}

impl RegValueData {
    pub fn as_dword(&self) -> Option<u32> {
        match self {
            RegValueData::Dword(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            RegValueData::String(s) | RegValueData::ExpandString(s) => Some(s.as_str()),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum BackupEntry {
    /// A registry value. `original == None` means the value did not exist and
    /// must be *deleted* on revert.
    Registry { hive: Hive, path: String, name: String, original: Option<RegValueData> },
    /// A registry key that did not exist before we wrote into it. Removed on
    /// revert (only if it is empty again, so we never delete foreign data).
    RegistryKeyCreated { hive: Hive, path: String },
    /// A file. `backup_copy == None` means the file did not exist and must be
    /// deleted on revert; otherwise the copy is restored over it.
    File { path: PathBuf, backup_copy: Option<PathBuf> },
    /// Active power scheme before we switched. Our own scheme is found by name on revert.
    PowerScheme { original_active: String },
    /// A single power setting value (AC/DC index) on a given scheme.
    PowerSetting { scheme: String, subgroup: String, setting: String, ac: u32, dc: u32 },
    /// A Windows service's start type and run state.
    Service { name: String, start: u32, delayed_auto: bool, was_running: bool },
    /// Memory compression state (MMAgent).
    MemoryCompression { enabled: bool },
}

impl BackupEntry {
    /// Stable identity of the *thing* backed up. Used to merge later backups
    /// (e.g. a new network adapter) without ever replacing a true original.
    pub fn identity(&self) -> String {
        match self {
            BackupEntry::Registry { hive, path, name, .. } => {
                format!("reg:{}\\{}\\{}", hive.short(), path.to_lowercase(), name.to_lowercase())
            }
            BackupEntry::RegistryKeyCreated { hive, path } => {
                format!("regkey:{}\\{}", hive.short(), path.to_lowercase())
            }
            BackupEntry::File { path, .. } => format!("file:{}", path.display().to_string().to_lowercase()),
            BackupEntry::PowerScheme { .. } => "power_scheme".into(),
            BackupEntry::PowerSetting { scheme, setting, .. } => {
                format!("power:{}:{}", scheme.to_lowercase(), setting.to_lowercase())
            }
            BackupEntry::Service { name, .. } => format!("svc:{}", name.to_lowercase()),
            BackupEntry::MemoryCompression { .. } => "mmagent".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModuleBackup {
    pub module_id: String,
    pub module_name: String,
    pub created_at: DateTime<Utc>,
    /// Monotonic sequence so restore can run in exact reverse order.
    pub sequence: u64,
    pub entries: Vec<BackupEntry>,
}

/// Contents of `backup.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BackupStore {
    pub format_version: u32,
    pub machine: String,
    pub next_sequence: u64,
    pub modules: BTreeMap<String, ModuleBackup>,
}

impl Default for BackupStore {
    fn default() -> Self {
        Self {
            format_version: 1,
            machine: std::env::var("COMPUTERNAME").unwrap_or_default(),
            next_sequence: 1,
            modules: BTreeMap::new(),
        }
    }
}
