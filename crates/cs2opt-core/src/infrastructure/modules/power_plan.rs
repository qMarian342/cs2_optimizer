//! Reference implementation #2: power plan modules driven by `powercfg`.
//!
//! * `PowerPlanModule`   – duplicates *Ultimate Performance* into a scheme named
//!   "CS2 Optimizer Ultimate", sets minimum processor state to 100 % and
//!   activates it. Revert re-activates the original scheme and deletes ours.
//! * `CoreParkingModule` – sets "Processor performance core parking min cores"
//!   (CPMINCORES, subgroup 54533251-…) to 100 % on the active scheme, i.e. no
//!   core may be parked. Revert restores the exact previous AC/DC indices.
//!
//! All parsing is locale-independent (GUIDs and 0x… hex values only).

use crate::domain::{
    BackupEntry, Category, CommandRunner, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType,
};
use crate::infrastructure::shell::run_ok;
use regex::Regex;

pub const SUB_PROCESSOR: &str = "54533251-82be-4824-96c1-47b60b740d00";
pub const PROCTHROTTLEMIN: &str = "893dee8e-2bef-41e0-89c6-b55d0929964c";
pub const CPMINCORES: &str = "0cc5b647-c1df-4637-891a-dec35c318583";
pub const ULTIMATE: &str = "e9a42b02-d5df-448d-aa00-03f14749eb61";
pub const HIGH_PERFORMANCE: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
pub const BALANCED: &str = "381b4222-f694-41f0-9685-ff5bb260df2e";
pub const PLAN_NAME: &str = "CS2 Optimizer Ultimate";

fn guid_re() -> Regex {
    Regex::new(r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}").unwrap()
}

pub fn first_guid(s: &str) -> Option<String> {
    guid_re().find(s).map(|m| m.as_str().to_lowercase())
}

/// (guid, full line) of every scheme from `powercfg /list`.
pub fn list_schemes(runner: &dyn CommandRunner) -> OptResult<Vec<(String, String)>> {
    let out = run_ok(runner, "powercfg", &["/list"])?;
    Ok(out
        .stdout
        .lines()
        .filter_map(|l| first_guid(l).map(|g| (g, l.trim().to_string())))
        .collect())
}

/// (guid, line) of the active scheme.
pub fn active_scheme(runner: &dyn CommandRunner) -> OptResult<(String, String)> {
    let out = run_ok(runner, "powercfg", &["/getactivescheme"])?;
    let guid = first_guid(&out.stdout).ok_or_else(|| OptError::command("powercfg /getactivescheme", "no GUID in output"))?;
    Ok((guid, out.stdout.trim().to_string()))
}

/// Parse `powercfg /query` output: the last two 0x… values are the current AC and DC index.
pub fn parse_ac_dc(query_output: &str) -> Option<(u32, u32)> {
    let re = Regex::new(r"0x([0-9a-fA-F]{8})").unwrap();
    let vals: Vec<u32> = re.captures_iter(query_output).filter_map(|c| u32::from_str_radix(&c[1], 16).ok()).collect();
    if vals.len() < 2 {
        return None;
    }
    Some((vals[vals.len() - 2], vals[vals.len() - 1]))
}

pub fn query_setting(runner: &dyn CommandRunner, scheme: &str, sub: &str, setting: &str) -> OptResult<(u32, u32)> {
    let out = run_ok(runner, "powercfg", &["/query", scheme, sub, setting])?;
    if let Some(v) = parse_ac_dc(&out.stdout) {
        return Ok(v);
    }
    // Hidden settings (core parking is hidden by default) are listed by /qh.
    let out = run_ok(runner, "powercfg", &["/qh", scheme, sub, setting])?;
    parse_ac_dc(&out.stdout).ok_or_else(|| OptError::command(format!("powercfg /query {setting}"), "could not parse AC/DC values"))
}

pub fn set_setting(runner: &dyn CommandRunner, scheme: &str, sub: &str, setting: &str, ac: u32, dc: u32) -> OptResult<()> {
    run_ok(runner, "powercfg", &["/setacvalueindex", scheme, sub, setting, &ac.to_string()])?;
    run_ok(runner, "powercfg", &["/setdcvalueindex", scheme, sub, setting, &dc.to_string()])?;
    Ok(())
}

// ---------------------------------------------------------------- PowerPlan

pub struct PowerPlanModule;

impl PowerPlanModule {
    fn our_schemes(runner: &dyn CommandRunner) -> OptResult<Vec<String>> {
        Ok(list_schemes(runner)?.into_iter().filter(|(_, l)| l.contains(PLAN_NAME)).map(|(g, _)| g).collect())
    }
}

impl OptimizationModule for PowerPlanModule {
    fn id(&self) -> &'static str {
        "power.ultimate_plan"
    }
    fn name(&self) -> &'static str {
        "Ultimate Performance power plan"
    }
    fn description(&self) -> &'static str {
        "Creates and activates an 'Ultimate Performance' copy with minimum processor state 100%. Restore re-activates your previous plan and deletes the copy."
    }
    fn category(&self) -> Category {
        Category::PowerCpu
    }
    fn included_in(&self, p: ProfileType) -> bool {
        matches!(p, ProfileType::Basic | ProfileType::Full | ProfileType::Custom)
    }

    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        Ok(active_scheme(ctx.runner.as_ref())?.1.contains(PLAN_NAME))
    }

    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        let (guid, line) = active_scheme(ctx.runner.as_ref())?;
        // If ours is already active (backup lost), fall back to Balanced as the original.
        let original = if line.contains(PLAN_NAME) { BALANCED.to_string() } else { guid };
        Ok(vec![BackupEntry::PowerScheme { original_active: original }])
    }

    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        let guid = match Self::our_schemes(r)?.into_iter().next() {
            Some(g) => g,
            None => {
                // Ultimate may be unavailable on some editions → fall back to High performance.
                let out = run_ok(r, "powercfg", &["-duplicatescheme", ULTIMATE])
                    .or_else(|_| run_ok(r, "powercfg", &["-duplicatescheme", HIGH_PERFORMANCE]))?;
                let g = first_guid(&out.stdout).ok_or_else(|| OptError::command("powercfg -duplicatescheme", "no GUID returned"))?;
                run_ok(r, "powercfg", &["-changename", &g, PLAN_NAME, "Created by CS2 Optimizer. Safe to delete."])?;
                g
            }
        };
        set_setting(r, &guid, SUB_PROCESSOR, PROCTHROTTLEMIN, 100, 100)?;
        run_ok(r, "powercfg", &["-setactive", &guid])?;
        Ok(())
    }

    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        let original = entries
            .iter()
            .find_map(|e| match e {
                BackupEntry::PowerScheme { original_active } => Some(original_active.clone()),
                _ => None,
            })
            .unwrap_or_else(|| BALANCED.to_string());
        if run_ok(r, "powercfg", &["-setactive", &original]).is_err() {
            run_ok(r, "powercfg", &["-setactive", BALANCED])?;
        }
        for g in Self::our_schemes(r)? {
            run_ok(r, "powercfg", &["-delete", &g])?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------- CoreParking

pub struct CoreParkingModule;

impl OptimizationModule for CoreParkingModule {
    fn id(&self) -> &'static str {
        "power.core_parking"
    }
    fn name(&self) -> &'static str {
        "Disable CPU core parking"
    }
    fn description(&self) -> &'static str {
        "Sets 'core parking min cores' (CPMINCORES, subgroup 54533251-…) to 100% on the active plan so no core is parked. Original AC/DC values are restored on revert."
    }
    fn category(&self) -> Category {
        Category::PowerCpu
    }
    fn included_in(&self, _p: ProfileType) -> bool {
        true
    }

    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let (ac, dc) = query_setting(ctx.runner.as_ref(), "scheme_current", SUB_PROCESSOR, CPMINCORES)?;
        Ok(ac == 100 && dc == 100)
    }

    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        let r = ctx.runner.as_ref();
        let (scheme, _) = active_scheme(r)?;
        let (ac, dc) = query_setting(r, &scheme, SUB_PROCESSOR, CPMINCORES)?;
        Ok(vec![BackupEntry::PowerSetting {
            scheme,
            subgroup: SUB_PROCESSOR.into(),
            setting: CPMINCORES.into(),
            ac,
            dc,
        }])
    }

    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        set_setting(r, "scheme_current", SUB_PROCESSOR, CPMINCORES, 100, 100)?;
        run_ok(r, "powercfg", &["-setactive", "scheme_current"])?;
        Ok(())
    }

    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        let schemes: Vec<String> = list_schemes(r)?.into_iter().map(|(g, _)| g).collect();
        for e in entries {
            if let BackupEntry::PowerSetting { scheme, subgroup, setting, ac, dc } = e {
                // The scheme may already be gone (e.g. our Ultimate copy) – nothing to restore then.
                if schemes.iter().any(|g| g.eq_ignore_ascii_case(scheme)) {
                    set_setting(r, scheme, subgroup, setting, *ac, *dc)?;
                }
            }
        }
        run_ok(r, "powercfg", &["-setactive", "scheme_current"])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_query_any_locale() {
        let out = "Power Scheme GUID: 381b4222-f694-41f0-9685-ff5bb260df2e  (Balanced)\n  Subgroup GUID: 54533251-82be-4824-96c1-47b60b740d00  (Processor power management)\n    Power Setting GUID: 0cc5b647-c1df-4637-891a-dec35c318583  (Processor performance core parking min cores)\n      Minimum Possible Setting: 0x00000000\n      Maximum Possible Setting: 0x00000064\n      Possible Settings increment: 0x00000001\n      Possible Settings units: %\n    Current AC Power Setting Index: 0x00000064\n    Current DC Power Setting Index: 0x0000000a\n";
        assert_eq!(parse_ac_dc(out), Some((100, 10)));
        let ro = "Index setare curentă alimentare c.a.: 0x00000032\nIndex setare curentă alimentare c.c.: 0x00000005";
        assert_eq!(parse_ac_dc(ro), Some((50, 5)));
        assert_eq!(first_guid(out).as_deref(), Some("381b4222-f694-41f0-9685-ff5bb260df2e"));
    }
}
