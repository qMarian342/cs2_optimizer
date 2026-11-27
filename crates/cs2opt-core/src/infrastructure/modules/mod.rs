//! Module catalog. Order = apply order; restore runs in exact reverse.

pub mod memory_compression;
pub mod power_plan;
pub mod registry_tweak;
pub mod services;

use self::memory_compression::MemoryCompressionModule;
use self::power_plan::{CoreParkingModule, PowerPlanModule};
use self::registry_tweak::{RegTarget, RegistryTweakModule};
use self::services::ServicesModule;
use crate::domain::{Category, Hive, ModuleContext, OptError, OptResult, OptimizationModule, RegValueData};
use crate::infrastructure::cs2::{autoexec::AutoexecModule, launch_options::LaunchOptionsModule, video::VideoConfigModule};
use crate::infrastructure::runtime::{RUNTIME_KEY, VAL_AFFINITY, VAL_TIMER};
use std::sync::Arc;

use Hive::{CurrentUser as HKCU, LocalMachine as HKLM};

const BASIC_AND_FULL: (bool, bool) = (true, true);
const FULL_ONLY: (bool, bool) = (false, true);

const SYSTEM_PROFILE: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile";
const GAMES_TASK: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile\\Tasks\\Games";
const IFEO_CS2: &str = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\cs2.exe\\PerfOptions";
const LAYERS: &str = "Software\\Microsoft\\Windows NT\\CurrentVersion\\AppCompatFlags\\Layers";
const GPU_PREFS: &str = "Software\\Microsoft\\DirectX\\UserGpuPreferences";
const TCPIP_IFACES: &str = "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces";
const FSO_FLAG: &str = "DISABLEDXMAXIMIZEDWINDOWEDMODE";

fn cs2_exe(ctx: &ModuleContext) -> OptResult<String> {
    ctx.hardware
        .cs2
        .as_ref()
        .map(|c| c.exe_path.display().to_string())
        .ok_or_else(|| OptError::NotApplicable("CS2 installation not found".into()))
}

fn require_cs2(ctx: &ModuleContext) -> OptResult<()> {
    cs2_exe(ctx).map(|_| ())
}

/// Merge our compat flag into whatever flags the user already has for cs2.exe.
fn fso_value(existing: Option<&str>) -> String {
    match existing.map(str::trim) {
        Some(e) if e.split_whitespace().any(|f| f.eq_ignore_ascii_case(FSO_FLAG)) => e.to_string(),
        Some(e) if e.starts_with('~') => format!("{e} {FSO_FLAG}"),
        Some(e) if !e.is_empty() => format!("~ {e} {FSO_FLAG}"),
        _ => format!("~ {FSO_FLAG}"),
    }
}

/// TCP/IP interfaces that actually have an IPv4 address (DHCP or static).
fn active_interfaces(ctx: &ModuleContext) -> OptResult<Vec<String>> {
    let reg = ctx.registry.as_ref();
    let mut out = Vec::new();
    for guid in reg.subkeys(HKLM, TCPIP_IFACES)? {
        let path = format!("{TCPIP_IFACES}\\{guid}");
        let dhcp = reg.read(HKLM, &path, "DhcpIPAddress")?;
        let dhcp_ok = dhcp.as_ref().and_then(|v| v.as_str()).map(|s| !s.is_empty() && s != "0.0.0.0").unwrap_or(false);
        let static_ok = match reg.read(HKLM, &path, "IPAddress")? {
            // REG_MULTI_SZ: non-empty and not just "0.0.0.0"
            Some(RegValueData::Raw { bytes, .. }) => {
                let s: String = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).filter(|w| *w != 0).map(|w| char::from_u32(w as u32).unwrap_or('?')).collect();
                !s.is_empty() && s != "0.0.0.0"
            }
            Some(v) => v.as_str().map(|s| !s.is_empty() && s != "0.0.0.0").unwrap_or(false),
            None => false,
        };
        if dhcp_ok || static_ok {
            out.push(path);
        }
    }
    Ok(out)
}

pub fn catalog() -> Vec<Arc<dyn OptimizationModule>> {
    let mut m: Vec<Arc<dyn OptimizationModule>> = Vec::new();

    // ---------------------------------------------------------- Power & CPU
    m.push(Arc::new(PowerPlanModule));
    m.push(Arc::new(CoreParkingModule));
    m.push(Arc::new(RegistryTweakModule::fixed(
        "cpu.cs2_priority",
        "cs2.exe High CPU priority (IFEO)",
        "Image File Execution Options → PerfOptions → CpuPriorityClass = 3 (High) for cs2.exe. Applied by Windows every time CS2 starts.",
        Category::PowerCpu,
        BASIC_AND_FULL,
        false,
        vec![RegTarget::dword(HKLM, IFEO_CS2, "CpuPriorityClass", 3)],
    )));
    m.push(Arc::new(RegistryTweakModule {
        id: "cpu.cs2_affinity",
        name: "cs2.exe CPU affinity (selected cores)",
        description: "Pins cs2.exe to the physical/P-cores you tick in Custom mode. Applied by this app's session watcher each time CS2 starts (keep the app open/minimized).",
        category: Category::PowerCpu,
        in_basic: false,
        in_full: false,
        reboot: false,
        targets: Box::new(|ctx| {
            Ok(match ctx.settings.affinity_mask {
                Some(mask) if mask != 0 => vec![RegTarget::new(HKLM, RUNTIME_KEY, VAL_AFFINITY, RegValueData::Qword(mask))],
                _ => vec![],
            })
        }),
        check: Some(Box::new(|ctx| match ctx.settings.affinity_mask {
            Some(m) if m != 0 => Ok(()),
            _ => Err(OptError::NotApplicable("no cores selected in the affinity picker".into())),
        })),
    }));

    // ---------------------------------------------------------- Graphics & latency
    m.push(Arc::new(RegistryTweakModule::fixed(
        "gfx.game_mode",
        "Enable Game Mode",
        "HKCU GameBar AutoGameModeEnabled/AllowAutoGameMode = 1.",
        Category::GraphicsLatency,
        BASIC_AND_FULL,
        false,
        vec![
            RegTarget::dword(HKCU, "Software\\Microsoft\\GameBar", "AutoGameModeEnabled", 1),
            RegTarget::dword(HKCU, "Software\\Microsoft\\GameBar", "AllowAutoGameMode", 1),
        ],
    )));
    m.push(Arc::new(RegistryTweakModule::fixed(
        "gfx.hags",
        "Hardware-accelerated GPU scheduling",
        "GraphicsDrivers HwSchMode = 2. Needs a supporting GPU/driver (GTX 10-series+/RX 5000+). Reboot required.",
        Category::GraphicsLatency,
        BASIC_AND_FULL,
        true,
        vec![RegTarget::dword(HKLM, "SYSTEM\\CurrentControlSet\\Control\\GraphicsDrivers", "HwSchMode", 2)],
    )));
    m.push(Arc::new(RegistryTweakModule {
        id: "gfx.fso_cs2",
        name: "Disable Fullscreen Optimizations (cs2.exe)",
        description: "AppCompatFlags\\Layers → '~ DISABLEDXMAXIMIZEDWINDOWEDMODE' for cs2.exe. Existing compatibility flags are kept.",
        category: Category::GraphicsLatency,
        in_basic: true,
        in_full: true,
        reboot: false,
        targets: Box::new(|ctx| {
            let exe = cs2_exe(ctx)?;
            let cur = ctx.registry.read(HKCU, LAYERS, &exe)?;
            Ok(vec![RegTarget::string(HKCU, LAYERS, &exe, &fso_value(cur.as_ref().and_then(|v| v.as_str())))])
        }),
        check: Some(Box::new(require_cs2)),
    }));
    m.push(Arc::new(RegistryTweakModule::fixed(
        "latency.timer_resolution",
        "0.5 ms timer resolution while CS2 runs",
        "Enables GlobalTimerResolutionRequests (Win11) and lets the session watcher hold NtSetTimerResolution(0.5 ms) only while cs2.exe is running. Keep the app open/minimized.",
        Category::GraphicsLatency,
        BASIC_AND_FULL,
        true,
        vec![
            RegTarget::dword(HKLM, "SYSTEM\\CurrentControlSet\\Control\\Session Manager\\kernel", "GlobalTimerResolutionRequests", 1),
            RegTarget::dword(HKLM, RUNTIME_KEY, VAL_TIMER, 1),
        ],
    )));
    m.push(Arc::new(RegistryTweakModule::fixed(
        "latency.mmcss",
        "MMCSS gaming priority",
        "SystemResponsiveness = 0; Tasks\\Games: GPU Priority = 8, Priority = 6, Scheduling Category = High, SFIO Priority = High.",
        Category::GraphicsLatency,
        BASIC_AND_FULL,
        false,
        vec![
            RegTarget::dword(HKLM, SYSTEM_PROFILE, "SystemResponsiveness", 0),
            RegTarget::dword(HKLM, GAMES_TASK, "GPU Priority", 8),
            RegTarget::dword(HKLM, GAMES_TASK, "Priority", 6),
            RegTarget::string(HKLM, GAMES_TASK, "Scheduling Category", "High"),
            RegTarget::string(HKLM, GAMES_TASK, "SFIO Priority", "High"),
        ],
    )));
    m.push(Arc::new(MemoryCompressionModule));

    // ---------------------------------------------------------- Visuals & bloat (Full / Custom)
    m.push(Arc::new(RegistryTweakModule::fixed(
        "visual.best_performance",
        "Visual effects: Best Performance",
        "VisualFXSetting = 2, no window animations/shadows/transparency (font smoothing kept). Takes effect after sign-out.",
        Category::VisualsBloat,
        FULL_ONLY,
        true,
        vec![
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\VisualEffects", "VisualFXSetting", 2),
            RegTarget::new(HKCU, "Control Panel\\Desktop", "UserPreferencesMask", RegValueData::Binary(vec![0x90, 0x12, 0x03, 0x80, 0x10, 0x00, 0x00, 0x00])),
            RegTarget::string(HKCU, "Control Panel\\Desktop\\WindowMetrics", "MinAnimate", "0"),
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "TaskbarAnimations", 0),
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "ListviewAlphaSelect", 0),
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\Advanced", "ListviewShadow", 0),
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize", "EnableTransparency", 0),
        ],
    )));
    m.push(Arc::new(ServicesModule {
        id: "bloat.services",
        name: "Disable SysMain & DiagTrack",
        description: "Disables SysMain (Superfetch) and DiagTrack (telemetry). Original start types and running state are restored on revert. Reboot recommended.",
        services: &["SysMain", "DiagTrack"],
        registry: vec![],
    }));
    m.push(Arc::new(ServicesModule {
        id: "bloat.xbox_gamebar",
        name: "Disable Xbox Game Bar & Game DVR",
        description: "Turns off Game Bar (Win+G), background capture/Game DVR and the Xbox Live auth/save/networking services. Xbox controller support (XboxGipSvc) is NOT touched.",
        services: &["XblAuthManager", "XblGameSave", "XboxNetApiSvc"],
        registry: vec![
            RegTarget::dword(HKCU, "System\\GameConfigStore", "GameDVR_Enabled", 0),
            RegTarget::dword(HKCU, "Software\\Microsoft\\Windows\\CurrentVersion\\GameDVR", "AppCaptureEnabled", 0),
            RegTarget::dword(HKCU, "Software\\Microsoft\\GameBar", "UseNexusForGameBarEnabled", 0),
            RegTarget::dword(HKLM, "SOFTWARE\\Policies\\Microsoft\\Windows\\GameDVR", "AllowGameDVR", 0),
        ],
    }));

    // ---------------------------------------------------------- Network
    m.push(Arc::new(RegistryTweakModule {
        id: "net.nagle",
        name: "Disable Nagle's algorithm",
        description: "TcpAckFrequency = 1 and TCPNoDelay = 1 on every connected adapter. (CS2 gameplay is UDP; this mainly helps TCP traffic.)",
        category: Category::Network,
        in_basic: true,
        in_full: true,
        reboot: true,
        targets: Box::new(|ctx| {
            Ok(active_interfaces(ctx)?
                .into_iter()
                .flat_map(|p| [RegTarget::dword(HKLM, &p, "TcpAckFrequency", 1), RegTarget::dword(HKLM, &p, "TCPNoDelay", 1)])
                .collect())
        }),
        check: None,
    }));
    m.push(Arc::new(RegistryTweakModule::fixed(
        "net.throttling",
        "Disable network throttling",
        "SystemProfile NetworkThrottlingIndex = 0xFFFFFFFF.",
        Category::Network,
        BASIC_AND_FULL,
        true,
        vec![RegTarget::dword(HKLM, SYSTEM_PROFILE, "NetworkThrottlingIndex", 0xFFFF_FFFF)],
    )));

    // ---------------------------------------------------------- GPU
    m.push(Arc::new(RegistryTweakModule {
        id: "gpu.preference",
        name: "High-performance GPU for cs2.exe",
        description: "DirectX UserGpuPreferences → GpuPreference=2 for cs2.exe (forces the dedicated GPU on laptops/iGPU systems). Driver-panel settings (shader cache, power mode) are listed in the GPU advisory.",
        category: Category::GpuDriver,
        in_basic: true,
        in_full: true,
        reboot: false,
        targets: Box::new(|ctx| Ok(vec![RegTarget::string(HKCU, GPU_PREFS, &cs2_exe(ctx)?, "GpuPreference=2;")])),
        check: Some(Box::new(require_cs2)),
    }));

    // ---------------------------------------------------------- CS2 engine
    m.push(Arc::new(AutoexecModule));
    m.push(Arc::new(VideoConfigModule));
    m.push(Arc::new(LaunchOptionsModule));

    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fso_merge() {
        assert_eq!(fso_value(None), "~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
        assert_eq!(fso_value(Some("~ HIGHDPIAWARE")), "~ HIGHDPIAWARE DISABLEDXMAXIMIZEDWINDOWEDMODE");
        assert_eq!(fso_value(Some("~ DISABLEDXMAXIMIZEDWINDOWEDMODE")), "~ DISABLEDXMAXIMIZEDWINDOWEDMODE");
    }

    #[test]
    fn ids_unique() {
        let c = catalog();
        let mut ids: Vec<_> = c.iter().map(|m| m.id()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), c.len());
    }
}
