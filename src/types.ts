// Mirrors the serde models in crates/cs2opt-core (snake_case fields) and
// src-tauri/src/presentation/dto.rs (camelCase fields).

export type ProfileType = "basic" | "full" | "custom";
export type VideoPreset = "competitive" | "max_fps";
export type XmpStatus = "active" | "off" | "unknown";
export type RebarStatus = "enabled" | "disabled" | "unknown";
export type GpuVendor = "nvidia" | "amd" | "intel" | "other";
export type Category =
  | "power_cpu"
  | "graphics_latency"
  | "visuals_bloat"
  | "network"
  | "gpu_driver"
  | "cs2_engine";
export type ResultStatus = "applied" | "already_applied" | "reverted" | "skipped" | "failed";

export interface RamInfo {
  total_gb: number;
  module_count: number;
  memory_type: string;
  configured_speed: number;
  rated_speed: number;
  part_number_speed: number | null;
  part_numbers: string[];
  xmp: XmpStatus;
  advisory: string | null;
}

export interface CpuCore {
  index: number;
  efficiency_class: number;
  is_performance: boolean;
  logical_processors: number[];
}

export interface CpuTopology {
  name: string;
  vendor: string;
  physical_cores: number;
  logical_processors: number;
  is_hybrid: boolean;
  p_cores: number;
  e_cores: number;
  smt: boolean;
  cores: CpuCore[];
}

export interface GpuInfo {
  name: string;
  vendor: GpuVendor;
  driver_version: string;
  refresh_rate: number | null;
  rebar: RebarStatus;
  largest_bar_mb: number | null;
}

export interface Cs2Install {
  steam_root: string;
  game_root: string;
  exe_path: string;
  cfg_dir: string;
  user_ids: string[];
}

export interface HardwareReport {
  os: string;
  is_admin: boolean;
  ram: RamInfo | null;
  cpu: CpuTopology | null;
  gpu: GpuInfo | null;
  cs2: Cs2Install | null;
  warnings: string[];
}

export interface ModuleStatus {
  id: string;
  name: string;
  description: string;
  category: Category;
  category_label: string;
  in_basic: boolean;
  in_full: boolean;
  requires_reboot: boolean;
  applied: boolean;
  has_backup: boolean;
  unavailable_reason: string | null;
}

export interface OptimizationSettings {
  profile: ProfileType;
  fps_max: number;
  affinity_mask: number | null;
  video_preset: VideoPreset;
  selected_modules: string[];
  create_restore_point: boolean;
}

export interface Overview {
  hardware: HardwareReport;
  modules: ModuleStatus[];
  suggestedFpsMax: number;
  lastSettings: OptimizationSettings;
  backupPath: string;
  dataDir: string;
}

export interface ModuleResult {
  id: string;
  name: string;
  status: ResultStatus;
  message: string | null;
}

export interface OperationReport {
  results: ModuleResult[];
  reboot_required: boolean;
  restore_point: string | null;
  backup_path: string;
}

export interface SessionStatus {
  cs2_running: boolean;
  pid: number | null;
  timer_enabled: boolean;
  timer_active: boolean;
  current_resolution_ms: number | null;
  affinity_mask: number | null;
  affinity_applied: boolean;
  last_error: string | null;
}

export interface CustomRequest {
  selectedModules: string[];
  fpsMax: number;
  affinityCores: number[];
  videoPreset: VideoPreset;
  createRestorePoint: boolean;
}
