use crate::domain::ModuleInfo;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ResultStatus {
    Applied,
    AlreadyApplied,
    Reverted,
    Skipped,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleResult {
    pub id: String,
    pub name: String,
    pub status: ResultStatus,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OperationReport {
    pub results: Vec<ModuleResult>,
    pub reboot_required: bool,
    pub restore_point: Option<String>,
    pub backup_path: String,
}

impl OperationReport {
    pub fn push(&mut self, id: &str, name: &str, status: ResultStatus, message: Option<String>) {
        self.results.push(ModuleResult {
            id: id.to_string(),
            name: name.to_string(),
            status,
            message,
        });
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleStatus {
    #[serde(flatten)]
    pub info: ModuleInfo,
    pub applied: bool,
    pub has_backup: bool,
    /// Why the module cannot be applied on this machine, if so.
    pub unavailable_reason: Option<String>,
}
