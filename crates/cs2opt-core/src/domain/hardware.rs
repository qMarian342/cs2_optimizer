use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum XmpStatus {
    /// Running above JEDEC base / at the kit's rated speed.
    Active,
    /// Running at a JEDEC base speed while the kit is rated higher (or likely is).
    Off,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RamInfo {
    pub total_gb: f64,
    pub module_count: u32,
    /// DDR4 / DDR5 / ...
    pub memory_type: String,
    /// Speed the RAM is currently running at (MT/s).
    pub configured_speed: u32,
    /// Speed reported by SPD/WMI `Speed` (often the JEDEC speed).
    pub rated_speed: u32,
    /// Speed parsed from the kit part number (e.g. F4-3600C16 → 3600), if any.
    pub part_number_speed: Option<u32>,
    pub part_numbers: Vec<String>,
    pub xmp: XmpStatus,
    pub advisory: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuCore {
    pub index: u32,
    pub efficiency_class: u8,
    pub is_performance: bool,
    pub logical_processors: Vec<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuTopology {
    pub name: String,
    pub vendor: String,
    pub physical_cores: u32,
    pub logical_processors: u32,
    pub is_hybrid: bool,
    pub p_cores: u32,
    pub e_cores: u32,
    pub smt: bool,
    pub cores: Vec<CpuCore>,
}

impl CpuTopology {
    /// Affinity mask with every logical processor of the given physical cores.
    pub fn mask_for_cores(&self, core_indices: &[u32]) -> u64 {
        self.cores
            .iter()
            .filter(|c| core_indices.contains(&c.index))
            .flat_map(|c| c.logical_processors.iter())
            .filter(|lp| **lp < 64)
            .fold(0u64, |m, lp| m | (1u64 << lp))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GpuVendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RebarStatus {
    Enabled,
    Disabled,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuInfo {
    pub name: String,
    pub vendor: GpuVendor,
    pub driver_version: String,
    pub refresh_rate: Option<u32>,
    pub rebar: RebarStatus,
    /// Largest PCI memory window (MB). >256 MB means Resizable BAR is active.
    pub largest_bar_mb: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cs2Install {
    pub steam_root: PathBuf,
    /// `...\Counter-Strike Global Offensive`
    pub game_root: PathBuf,
    /// `...\game\bin\win64\cs2.exe`
    pub exe_path: PathBuf,
    /// `...\game\csgo\cfg`
    pub cfg_dir: PathBuf,
    /// Steam3 account IDs under `userdata` that have CS2 (730) data.
    pub user_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HardwareReport {
    pub os: String,
    pub is_admin: bool,
    pub ram: Option<RamInfo>,
    pub cpu: Option<CpuTopology>,
    pub gpu: Option<GpuInfo>,
    pub cs2: Option<Cs2Install>,
    pub warnings: Vec<String>,
}

impl HardwareReport {
    pub fn total_ram_gb(&self) -> f64 {
        self.ram.as_ref().map(|r| r.total_gb).unwrap_or(0.0)
    }
    pub fn physical_cores(&self) -> u32 {
        self.cpu.as_ref().map(|c| c.physical_cores).unwrap_or(0)
    }
}
