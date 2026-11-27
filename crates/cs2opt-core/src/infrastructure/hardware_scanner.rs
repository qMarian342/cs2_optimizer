//! Read-only hardware scanner. WMI/SMBIOS data comes from CIM queries
//! (`Get-CimInstance`, i.e. WMI) returned as JSON; CPU topology from
//! `GetLogicalProcessorInformationEx`; CS2 install from the registry.

use super::{cpu_topology, process, steam};
use crate::domain::{
    CommandRunner, CpuCore, CpuTopology, GpuInfo, GpuVendor, HardwareReport, HardwareScanner, RamInfo,
    RebarStatus, RegistryPort, XmpStatus,
};
use regex::Regex;
use serde_json::Value;
use std::sync::Arc;

pub struct WindowsHardwareScanner {
    registry: Arc<dyn RegistryPort>,
    runner: Arc<dyn CommandRunner>,
}

impl WindowsHardwareScanner {
    pub fn new(registry: Arc<dyn RegistryPort>, runner: Arc<dyn CommandRunner>) -> Self {
        Self { registry, runner }
    }
}

const WMI_SCRIPT: &str = r#"
$ram  = @(Get-CimInstance Win32_PhysicalMemory | Select-Object Capacity,Speed,ConfiguredClockSpeed,SMBIOSMemoryType,PartNumber,Manufacturer)
$cpu  = Get-CimInstance Win32_Processor | Select-Object -First 1 Name,Manufacturer,NumberOfCores,NumberOfLogicalProcessors
$vcs  = @(Get-CimInstance Win32_VideoController)
$gpus = @($vcs | Select-Object Name,AdapterCompatibility,DriverVersion,CurrentRefreshRate,PNPDeviceID)
$bars = @()
foreach ($g in $vcs) {
  $max = 0
  try {
    $id  = $g.PNPDeviceID.Replace('\','\\')
    $pnp = Get-CimInstance Win32_PnPEntity -Filter "DeviceID='$id'" -ErrorAction Stop
    foreach ($m in @(Get-CimAssociatedInstance -InputObject $pnp -ResultClassName Win32_DeviceMemoryAddress -ErrorAction Stop)) {
      $sz = [uint64]$m.EndingAddress - [uint64]$m.StartingAddress + 1
      if ($sz -gt $max) { $max = $sz }
    }
  } catch {}
  $bars += [pscustomobject]@{ PNPDeviceID = $g.PNPDeviceID; MaxBar = [uint64]$max }
}
$os = Get-CimInstance Win32_OperatingSystem | Select-Object Caption,Version,BuildNumber
[pscustomobject]@{ ram = $ram; cpu = $cpu; gpus = $gpus; bars = $bars; os = $os } | ConvertTo-Json -Depth 5 -Compress
"#;

fn num(v: &Value) -> u64 {
    v.as_u64()
        .or_else(|| v.as_f64().map(|f| f as u64))
        .or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))
        .unwrap_or(0)
}

fn text(v: &Value) -> String {
    v.as_str().unwrap_or("").trim().to_string()
}

fn arr(v: &Value) -> Vec<Value> {
    match v {
        Value::Array(a) => a.clone(),
        Value::Null => vec![],
        other => vec![other.clone()],
    }
}

/// Extract a rated speed from common kit part numbers:
/// G.Skill `F4-3600C16…`, Corsair `CMK16GX4M2B3200C16`, `CMH32GX5M2B6000C30`,
/// Kingston FURY `KF432C16BB/8` (→3200), `KF560C36…` (→6000).
pub fn part_number_speed(part: &str) -> Option<u32> {
    let p = part.trim().to_uppercase();
    let kingston = Regex::new(r"^KF\d(\d{2})C\d").unwrap();
    if let Some(c) = kingston.captures(&p) {
        return c[1].parse::<u32>().ok().map(|v| v * 100).filter(|v| (2400..=9600).contains(v));
    }
    let four = Regex::new(r"(?:^|[^0-9])([2-9][0-9]{3})(?:[^0-9]|$)").unwrap();
    four.captures_iter(&p)
        .filter_map(|c| c[1].parse::<u32>().ok())
        .filter(|v| (2400..=9600).contains(v))
        .max()
}

/// XMP/EXPO heuristic. JEDEC base speeds: DDR4 ≤ 2666 typical defaults (2133/2400/2666),
/// DDR5 ≤ 4800 typical defaults (4800/5600 are JEDEC too, so only flagged with evidence).
pub fn assess_xmp(mem_type: &str, configured: u32, rated: u32, part_speed: Option<u32>) -> (XmpStatus, Option<String>) {
    if configured == 0 {
        return (XmpStatus::Unknown, None);
    }
    if let Some(ps) = part_speed {
        if ps > configured + 100 {
            return (
                XmpStatus::Off,
                Some(format!(
                    "RAM is rated {ps} MT/s but runs at {configured} MT/s (JEDEC). Enable XMP/EXPO/DOCP in BIOS for a large CS2 1% low FPS gain."
                )),
            );
        }
        return (XmpStatus::Active, None);
    }
    if rated > 0 && configured > rated + 100 {
        return (XmpStatus::Active, None);
    }
    let jedec_default = match mem_type {
        "DDR4" => configured <= 2666,
        "DDR5" => configured <= 4800,
        "DDR3" => configured <= 1600,
        _ => false,
    };
    if jedec_default {
        return (
            XmpStatus::Off,
            Some(format!(
                "{mem_type} at {configured} MT/s is a JEDEC base speed – XMP/EXPO is probably disabled. Check your BIOS (XMP / EXPO / DOCP)."
            )),
        );
    }
    (XmpStatus::Unknown, None)
}

fn mem_type_name(code: u64) -> &'static str {
    match code {
        24 => "DDR3",
        26 => "DDR4",
        34 => "DDR5",
        35 => "LPDDR5",
        30 => "LPDDR4",
        _ => "Unknown",
    }
}

fn parse_ram(v: &Value) -> Option<RamInfo> {
    let sticks = arr(v);
    if sticks.is_empty() {
        return None;
    }
    let total: u64 = sticks.iter().map(|s| num(&s["Capacity"])).sum();
    let configured = sticks.iter().map(|s| num(&s["ConfiguredClockSpeed"]) as u32).filter(|x| *x > 0).min().unwrap_or(0);
    let rated = sticks.iter().map(|s| num(&s["Speed"]) as u32).max().unwrap_or(0);
    let mem_type = mem_type_name(sticks.iter().map(|s| num(&s["SMBIOSMemoryType"])).max().unwrap_or(0)).to_string();
    let parts: Vec<String> = sticks.iter().map(|s| text(&s["PartNumber"])).filter(|p| !p.is_empty()).collect();
    let part_speed = parts.iter().filter_map(|p| part_number_speed(p)).max();
    let (xmp, advisory) = assess_xmp(&mem_type, configured, rated, part_speed);
    Some(RamInfo {
        total_gb: (total as f64 / 1024f64.powi(3) * 10.0).round() / 10.0,
        module_count: sticks.len() as u32,
        memory_type: mem_type,
        configured_speed: configured,
        rated_speed: rated,
        part_number_speed: part_speed,
        part_numbers: parts,
        xmp,
        advisory,
    })
}

fn parse_cpu(v: &Value) -> Option<CpuTopology> {
    if v.is_null() {
        return None;
    }
    let physical = num(&v["NumberOfCores"]) as u32;
    let logical = num(&v["NumberOfLogicalProcessors"]) as u32;
    let cores: Vec<CpuCore> = cpu_topology::read_cores().unwrap_or_else(|| {
        // Fallback: assume LPs are numbered core-by-core.
        let per = logical.checked_div(physical).unwrap_or(1).max(1);
        (0..physical)
            .map(|i| CpuCore { index: i, efficiency_class: 0, is_performance: true, logical_processors: (i * per..i * per + per).collect() })
            .collect()
    });
    let p = cores.iter().filter(|c| c.is_performance).count() as u32;
    let e = cores.len() as u32 - p;
    Some(CpuTopology {
        name: text(&v["Name"]),
        vendor: text(&v["Manufacturer"]),
        physical_cores: if cores.is_empty() { physical } else { cores.len() as u32 },
        logical_processors: logical,
        is_hybrid: e > 0,
        p_cores: p,
        e_cores: e,
        smt: logical > physical,
        cores,
    })
}

fn vendor_of(pnp: &str, compat: &str) -> GpuVendor {
    let s = format!("{pnp} {compat}").to_uppercase();
    if s.contains("VEN_10DE") || s.contains("NVIDIA") {
        GpuVendor::Nvidia
    } else if s.contains("VEN_1002") || s.contains("AMD") || s.contains("ADVANCED MICRO") {
        GpuVendor::Amd
    } else if s.contains("VEN_8086") || s.contains("INTEL") {
        GpuVendor::Intel
    } else {
        GpuVendor::Other
    }
}

fn nvidia_bar1_mb(runner: &dyn CommandRunner) -> Option<u64> {
    let out = runner.run("nvidia-smi", &["-q", "-d", "MEMORY"]).ok()?;
    let idx = out.stdout.find("BAR1")?;
    let re = Regex::new(r"Total\s*:\s*(\d+)\s*MiB").unwrap();
    re.captures(&out.stdout[idx..]).and_then(|c| c[1].parse().ok())
}

fn parse_gpu(gpus: &Value, bars: &Value, runner: &dyn CommandRunner) -> Option<GpuInfo> {
    let list = arr(gpus);
    let bar_list = arr(bars);
    // Prefer a discrete GPU (NVIDIA/AMD) over an iGPU.
    let pick = list
        .iter()
        .max_by_key(|g| match vendor_of(&text(&g["PNPDeviceID"]), &text(&g["AdapterCompatibility"])) {
            GpuVendor::Nvidia | GpuVendor::Amd => 2,
            GpuVendor::Intel => 1,
            GpuVendor::Other => 0,
        })?;
    let pnp = text(&pick["PNPDeviceID"]);
    let vendor = vendor_of(&pnp, &text(&pick["AdapterCompatibility"]));
    let mut largest = bar_list
        .iter()
        .find(|b| text(&b["PNPDeviceID"]).eq_ignore_ascii_case(&pnp))
        .map(|b| num(&b["MaxBar"]) / (1024 * 1024))
        .filter(|mb| *mb > 0);
    if largest.is_none() && vendor == GpuVendor::Nvidia {
        largest = nvidia_bar1_mb(runner);
    }
    let rebar = match largest {
        Some(mb) if mb > 256 => RebarStatus::Enabled,
        Some(_) => RebarStatus::Disabled,
        None => RebarStatus::Unknown,
    };
    let refresh = num(&pick["CurrentRefreshRate"]) as u32;
    Some(GpuInfo {
        name: text(&pick["Name"]),
        vendor,
        driver_version: text(&pick["DriverVersion"]),
        refresh_rate: (refresh > 1).then_some(refresh),
        rebar,
        largest_bar_mb: largest,
    })
}

impl HardwareScanner for WindowsHardwareScanner {
    fn scan(&self) -> HardwareReport {
        let mut warnings = Vec::new();
        let json: Value = match self.runner.powershell(WMI_SCRIPT) {
            Ok(o) => serde_json::from_str(o.stdout.trim()).unwrap_or_else(|e| {
                warnings.push(format!("WMI query returned unexpected data: {e}"));
                Value::Null
            }),
            Err(e) => {
                warnings.push(format!("WMI query failed: {e}"));
                Value::Null
            }
        };

        let ram = parse_ram(&json["ram"]);
        let cpu = parse_cpu(&json["cpu"]);
        let gpu = parse_gpu(&json["gpus"], &json["bars"], self.runner.as_ref());
        let cs2 = steam::detect_cs2(self.registry.as_ref());
        let os = format!("{} (build {})", text(&json["os"]["Caption"]), text(&json["os"]["BuildNumber"]));

        if let Some(r) = &ram {
            if let Some(a) = &r.advisory {
                warnings.push(a.clone());
            }
        }
        if let Some(g) = &gpu {
            if g.rebar == RebarStatus::Disabled {
                warnings.push("Resizable BAR appears disabled. Enable 'Above 4G Decoding' + 'Re-Size BAR' in BIOS (CSM off).".into());
            }
        }
        if cs2.is_none() {
            warnings.push("CS2 installation not found – CS2 Engine modules will be skipped.".into());
        }

        HardwareReport { os, is_admin: process::is_elevated(), ram, cpu, gpu, cs2, warnings }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_numbers() {
        assert_eq!(part_number_speed("F4-3600C16-8GVKC"), Some(3600));
        assert_eq!(part_number_speed("CMK16GX4M2B3200C16"), Some(3200));
        assert_eq!(part_number_speed("CMH32GX5M2B6000C30"), Some(6000));
        assert_eq!(part_number_speed("KF432C16BB/8"), Some(3200));
        assert_eq!(part_number_speed("KF560C36-16"), Some(6000));
        assert_eq!(part_number_speed("M378A1K43CB2-CTD"), None);
    }

    #[test]
    fn xmp_logic() {
        assert_eq!(assess_xmp("DDR4", 2133, 2133, Some(3600)).0, XmpStatus::Off);
        assert_eq!(assess_xmp("DDR4", 3600, 2133, Some(3600)).0, XmpStatus::Active);
        assert_eq!(assess_xmp("DDR5", 4800, 4800, None).0, XmpStatus::Off);
        assert_eq!(assess_xmp("DDR5", 6000, 4800, None).0, XmpStatus::Active);
        assert_eq!(assess_xmp("DDR4", 3200, 3200, None).0, XmpStatus::Unknown);
    }

    #[test]
    fn ram_json() {
        let v: Value = serde_json::from_str(r#"[{"Capacity":17179869184,"Speed":4800,"ConfiguredClockSpeed":4800,"SMBIOSMemoryType":34,"PartNumber":"F5-6000J3038F16G"},{"Capacity":17179869184,"Speed":4800,"ConfiguredClockSpeed":4800,"SMBIOSMemoryType":34,"PartNumber":"F5-6000J3038F16G"}]"#).unwrap();
        let r = parse_ram(&v).unwrap();
        assert_eq!(r.total_gb, 32.0);
        assert_eq!(r.memory_type, "DDR5");
        assert_eq!(r.xmp, XmpStatus::Off);
    }
}
