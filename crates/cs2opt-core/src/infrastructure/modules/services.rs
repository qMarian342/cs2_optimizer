//! Disable Windows services (+ optional registry tweaks), fully reversible:
//! the original start type (incl. delayed auto-start) and running state are backed up.

use super::registry_tweak::{backup_targets, revert_registry_entries, targets_applied, RegTarget};
use crate::domain::{
    BackupEntry, Category, Hive, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType, RegValueData,
};
use crate::infrastructure::shell::run_ok;

const SVC_ROOT: &str = "SYSTEM\\CurrentControlSet\\Services";
const DISABLED: u32 = 4;

pub struct ServicesModule {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub services: &'static [&'static str],
    pub registry: Vec<RegTarget>,
}

fn start_value(ctx: &ModuleContext, svc: &str) -> OptResult<Option<u32>> {
    Ok(ctx
        .registry
        .read(Hive::LocalMachine, &format!("{SVC_ROOT}\\{svc}"), "Start")?
        .and_then(|v| v.as_dword()))
}

fn sc_start_type(start: u32, delayed: bool) -> &'static str {
    match (start, delayed) {
        (0, _) => "boot",
        (1, _) => "system",
        (2, true) => "delayed-auto",
        (2, false) => "auto",
        (3, _) => "demand",
        _ => "disabled",
    }
}

fn running_services(ctx: &ModuleContext, names: &[&str]) -> Vec<String> {
    let list = names.iter().map(|n| format!("'{n}'")).collect::<Vec<_>>().join(",");
    let script = format!(
        "Get-Service -Name {list} -ErrorAction SilentlyContinue | Where-Object {{ $_.Status -eq 'Running' }} | ForEach-Object {{ $_.Name }}"
    );
    ctx.runner
        .powershell(&script)
        .map(|o| o.stdout.lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect())
        .unwrap_or_default()
}

impl ServicesModule {
    fn installed<'a>(&'a self, ctx: &ModuleContext) -> Vec<&'a str> {
        self.services
            .iter()
            .copied()
            .filter(|s| matches!(start_value(ctx, s), Ok(Some(_))))
            .collect()
    }
}

impl OptimizationModule for ServicesModule {
    fn id(&self) -> &'static str {
        self.id
    }
    fn name(&self) -> &'static str {
        self.name
    }
    fn description(&self) -> &'static str {
        self.description
    }
    fn category(&self) -> Category {
        Category::VisualsBloat
    }
    fn requires_reboot(&self) -> bool {
        true
    }
    fn included_in(&self, p: ProfileType) -> bool {
        matches!(p, ProfileType::Full | ProfileType::Custom)
    }

    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let installed = self.installed(ctx);
        if installed.is_empty() && self.registry.is_empty() {
            return Ok(false);
        }
        for s in installed {
            if start_value(ctx, s)? != Some(DISABLED) {
                return Ok(false);
            }
        }
        targets_applied(ctx.registry.as_ref(), &self.registry)
    }

    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        let installed = self.installed(ctx);
        let running = running_services(ctx, &installed);
        let mut entries = Vec::new();
        for s in installed {
            let path = format!("{SVC_ROOT}\\{s}");
            let start = start_value(ctx, s)?.unwrap_or(3);
            let delayed = matches!(
                ctx.registry.read(Hive::LocalMachine, &path, "DelayedAutostart")?,
                Some(RegValueData::Dword(1))
            );
            entries.push(BackupEntry::Service {
                name: s.to_string(),
                start,
                delayed_auto: delayed,
                was_running: running.contains(&s.to_lowercase()),
            });
        }
        entries.extend(backup_targets(ctx.registry.as_ref(), &self.registry)?);
        Ok(entries)
    }

    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        for s in self.installed(ctx) {
            run_ok(r, "sc.exe", &["config", s, "start=", "disabled"])?;
            // Stopping may fail for protected services; the start type still applies after reboot.
            let _ = r.powershell(&format!("Stop-Service -Name '{s}' -Force -ErrorAction SilentlyContinue"));
        }
        for t in &self.registry {
            ctx.registry.write(t.hive, &t.path, &t.name, &t.value)?;
        }
        Ok(())
    }

    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        let r = ctx.runner.as_ref();
        let mut first_err: Option<OptError> = None;
        for e in entries {
            if let BackupEntry::Service { name, start, delayed_auto, was_running } = e {
                let res = run_ok(r, "sc.exe", &["config", name, "start=", sc_start_type(*start, *delayed_auto)]);
                if let Err(err) = res {
                    first_err.get_or_insert(err);
                    continue;
                }
                if *was_running {
                    let _ = r.powershell(&format!("Start-Service -Name '{name}' -ErrorAction SilentlyContinue"));
                }
            }
        }
        if let Err(e) = revert_registry_entries(ctx.registry.as_ref(), entries) {
            first_err.get_or_insert(e);
        }
        first_err.map_or(Ok(()), Err)
    }
}
