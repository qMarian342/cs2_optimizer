// Browser-only mock so the UI can be developed with `npm run dev` outside Tauri.
// Never used inside the real app.
import type { CustomRequest, ModuleStatus, OperationReport, Overview, ProfileType, SessionStatus } from "./types";

const M = (
  id: string, name: string, category: ModuleStatus["category"], label: string,
  basic: boolean, full: boolean, reboot = false, description = "",
): ModuleStatus => ({
  id, name, category, category_label: label, in_basic: basic, in_full: full,
  requires_reboot: reboot, description, applied: false, has_backup: false, unavailable_reason: null,
});

const PC = "Windows Power & CPU", GL = "Windows Graphics & Latency", VB = "Windows Visuals & Bloat",
  NW = "Network Stack", GD = "GPU Driver", CE = "CS2 Engine";

let modules: ModuleStatus[] = [
  M("power.ultimate_plan", "Ultimate Performance power plan", "power_cpu", PC, true, true, false, "Creates and activates an Ultimate Performance copy with min CPU state 100%."),
  M("power.core_parking", "Disable CPU core parking", "power_cpu", PC, true, true, false, "CPMINCORES = 100% on the active plan."),
  M("cpu.cs2_priority", "cs2.exe High CPU priority (IFEO)", "power_cpu", PC, true, true, false, "CpuPriorityClass = 3 for cs2.exe."),
  M("cpu.cs2_affinity", "cs2.exe CPU affinity (selected cores)", "power_cpu", PC, false, false, false, "Pins cs2.exe to the cores you tick."),
  M("gfx.game_mode", "Enable Game Mode", "graphics_latency", GL, true, true),
  M("gfx.hags", "Hardware-accelerated GPU scheduling", "graphics_latency", GL, true, true, true),
  M("gfx.fso_cs2", "Disable Fullscreen Optimizations (cs2.exe)", "graphics_latency", GL, true, true),
  M("latency.timer_resolution", "0.5 ms timer resolution while CS2 runs", "graphics_latency", GL, true, true, true),
  M("latency.mmcss", "MMCSS gaming priority", "graphics_latency", GL, true, true),
  M("mem.compression", "Disable memory compression (≥16 GB RAM)", "graphics_latency", GL, true, true, true),
  M("visual.best_performance", "Visual effects: Best Performance", "visuals_bloat", VB, false, true, true),
  M("bloat.services", "Disable SysMain & DiagTrack", "visuals_bloat", VB, false, true, true),
  M("bloat.xbox_gamebar", "Disable Xbox Game Bar & Game DVR", "visuals_bloat", VB, false, true, true),
  M("net.nagle", "Disable Nagle's algorithm", "network", NW, true, true, true),
  M("net.throttling", "Disable network throttling", "network", NW, true, true, true),
  M("gpu.preference", "High-performance GPU for cs2.exe", "gpu_driver", GD, true, true),
  M("cs2.autoexec", "CS2 autoexec.cfg", "cs2_engine", CE, true, true),
  M("cs2.video", "CS2 video settings (cs2_video.txt)", "cs2_engine", CE, true, true),
  M("cs2.launch_options", "CS2 launch options", "cs2_engine", CE, true, true),
];
modules = modules.map((m) => (m.id === "cs2.launch_options" ? { ...m, unavailable_reason: "Exit Steam completely first (tray icon → Exit)" } : m));

const cores = [
  ...Array.from({ length: 8 }, (_, i) => ({ index: i, efficiency_class: 1, is_performance: true, logical_processors: [i * 2, i * 2 + 1] })),
  ...Array.from({ length: 8 }, (_, i) => ({ index: 8 + i, efficiency_class: 0, is_performance: false, logical_processors: [16 + i] })),
];

const overview = (): Overview => ({
  hardware: {
    os: "Microsoft Windows 11 Pro (build 26100)",
    is_admin: true,
    ram: { total_gb: 32, module_count: 2, memory_type: "DDR5", configured_speed: 4800, rated_speed: 4800, part_number_speed: 6000, part_numbers: ["F5-6000J3038F16G"], xmp: "off", advisory: "RAM is rated 6000 MT/s but runs at 4800 MT/s (JEDEC). Enable XMP/EXPO/DOCP in BIOS." },
    cpu: { name: "13th Gen Intel(R) Core(TM) i7-13700K", vendor: "GenuineIntel", physical_cores: 16, logical_processors: 24, is_hybrid: true, p_cores: 8, e_cores: 8, smt: true, cores },
    gpu: { name: "NVIDIA GeForce RTX 4070", vendor: "nvidia", driver_version: "32.0.15.6614", refresh_rate: 240, rebar: "enabled", largest_bar_mb: 16384 },
    cs2: { steam_root: "C:\\Program Files (x86)\\Steam", game_root: "", exe_path: "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Counter-Strike Global Offensive\\game\\bin\\win64\\cs2.exe", cfg_dir: "", user_ids: ["123456"] },
    warnings: ["RAM is rated 6000 MT/s but runs at 4800 MT/s (JEDEC). Enable XMP/EXPO/DOCP in BIOS for a large CS2 1% low FPS gain."],
  },
  modules,
  suggestedFpsMax: 480,
  lastSettings: { profile: "basic", fps_max: 480, affinity_mask: null, video_preset: "competitive", selected_modules: [], create_restore_point: true },
  backupPath: "C:\\ProgramData\\CS2Optimizer\\backup.json",
  dataDir: "C:\\ProgramData\\CS2Optimizer",
});

const delay = <T,>(v: T) => new Promise<T>((r) => setTimeout(() => r(v), 600));

function report(ids: string[], status: "applied" | "reverted"): OperationReport {
  const results = modules.filter((m) => ids.includes(m.id)).map((m) =>
    m.unavailable_reason ? { id: m.id, name: m.name, status: "failed" as const, message: m.unavailable_reason } : { id: m.id, name: m.name, status, message: null });
  modules = modules.map((m) => (ids.includes(m.id) && !m.unavailable_reason ? { ...m, applied: status === "applied", has_backup: status === "applied" } : m));
  return { results, reboot_required: true, restore_point: status === "applied" ? "System Restore point created." : null, backup_path: overview().backupPath };
}

export const mockApi = {
  overview: () => delay(overview()),
  rescan: () => delay(overview()),
  applyProfile: (p: ProfileType, _fps: number | null) => delay(report(modules.filter((m) => (p === "basic" ? m.in_basic : m.in_full)).map((m) => m.id), "applied")),
  applyCustom: (r: CustomRequest) => delay(report(r.selectedModules, "applied")),
  restoreAll: () => delay(report(modules.filter((m) => m.has_backup).map((m) => m.id), "reverted")),
  session: (): Promise<SessionStatus> => Promise.resolve({ cs2_running: false, pid: null, timer_enabled: true, timer_active: false, current_resolution_ms: 15.625, affinity_mask: null, affinity_applied: false, last_error: null }),
  openDataDir: () => Promise.resolve(),
};
