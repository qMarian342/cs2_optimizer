//! Reference implementation #1: a generic, fully reversible registry module.
//!
//! A module is described by a function producing `RegTarget`s (static or
//! computed from the context, e.g. per network adapter or per cs2.exe path).
//! Backup records the original value of every target – or the fact that the
//! value / key did not exist – so revert can restore the machine exactly.

use crate::domain::{
    BackupEntry, Category, Hive, ModuleContext, OptError, OptResult, OptimizationModule, ProfileType,
    RegValueData, RegistryPort,
};

#[derive(Debug, Clone, PartialEq)]
pub struct RegTarget {
    pub hive: Hive,
    pub path: String,
    pub name: String,
    pub value: RegValueData,
}

impl RegTarget {
    pub fn new(hive: Hive, path: &str, name: &str, value: RegValueData) -> Self {
        Self { hive, path: path.to_string(), name: name.to_string(), value }
    }
    pub fn dword(hive: Hive, path: &str, name: &str, v: u32) -> Self {
        Self::new(hive, path, name, RegValueData::Dword(v))
    }
    pub fn string(hive: Hive, path: &str, name: &str, v: &str) -> Self {
        Self::new(hive, path, name, RegValueData::String(v.to_string()))
    }
}

pub type TargetsFn = Box<dyn Fn(&ModuleContext) -> OptResult<Vec<RegTarget>> + Send + Sync>;
pub type CheckFn = Box<dyn Fn(&ModuleContext) -> OptResult<()> + Send + Sync>;

pub struct RegistryTweakModule {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub in_basic: bool,
    pub in_full: bool,
    pub reboot: bool,
    pub targets: TargetsFn,
    pub check: Option<CheckFn>,
}

impl RegistryTweakModule {
    pub fn fixed(
        id: &'static str,
        name: &'static str,
        description: &'static str,
        category: Category,
        (in_basic, in_full): (bool, bool),
        reboot: bool,
        targets: Vec<RegTarget>,
    ) -> Self {
        Self {
            id,
            name,
            description,
            category,
            in_basic,
            in_full,
            reboot,
            targets: Box::new(move |_| Ok(targets.clone())),
            check: None,
        }
    }

    pub fn with_check(mut self, f: impl Fn(&ModuleContext) -> OptResult<()> + Send + Sync + 'static) -> Self {
        self.check = Some(Box::new(f));
        self
    }
}

/// Every ancestor key of `path` that does not exist yet, deepest first.
pub fn missing_keys(reg: &dyn RegistryPort, hive: Hive, path: &str) -> OptResult<Vec<String>> {
    let segs: Vec<&str> = path.trim_matches('\\').split('\\').collect();
    let mut missing = Vec::new();
    for i in (1..=segs.len()).rev() {
        let p = segs[..i].join("\\");
        if reg.key_exists(hive, &p)? {
            break;
        }
        missing.push(p);
    }
    Ok(missing)
}

/// Read-only: capture originals for a list of targets.
pub fn backup_targets(reg: &dyn RegistryPort, targets: &[RegTarget]) -> OptResult<Vec<BackupEntry>> {
    let mut entries = Vec::new();
    let mut seen_keys = std::collections::HashSet::new();
    for t in targets {
        for k in missing_keys(reg, t.hive, &t.path)? {
            if seen_keys.insert((t.hive, k.to_lowercase())) {
                entries.push(BackupEntry::RegistryKeyCreated { hive: t.hive, path: k });
            }
        }
        entries.push(BackupEntry::Registry {
            hive: t.hive,
            path: t.path.clone(),
            name: t.name.clone(),
            original: reg.read(t.hive, &t.path, &t.name)?,
        });
    }
    Ok(entries)
}

pub fn targets_applied(reg: &dyn RegistryPort, targets: &[RegTarget]) -> OptResult<bool> {
    for t in targets {
        if reg.read(t.hive, &t.path, &t.name)?.as_ref() != Some(&t.value) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Restore all `Registry` / `RegistryKeyCreated` entries. Values first (reverse
/// order), then created keys deepest-first, and only if they are empty again.
pub fn revert_registry_entries(reg: &dyn RegistryPort, entries: &[BackupEntry]) -> OptResult<()> {
    let mut first_err: Option<OptError> = None;
    for e in entries.iter().rev() {
        if let BackupEntry::Registry { hive, path, name, original } = e {
            let r = match original {
                Some(v) => reg.write(*hive, path, name, v),
                None => reg.delete_value(*hive, path, name),
            };
            if let Err(err) = r {
                first_err.get_or_insert(err);
            }
        }
    }
    let mut created: Vec<(Hive, &String)> = entries
        .iter()
        .filter_map(|e| match e {
            BackupEntry::RegistryKeyCreated { hive, path } => Some((*hive, path)),
            _ => None,
        })
        .collect();
    created.sort_by_key(|(_, p)| std::cmp::Reverse(p.matches('\\').count()));
    for (hive, path) in created {
        if let Err(err) = reg.delete_key_if_empty(hive, path) {
            first_err.get_or_insert(err);
        }
    }
    first_err.map_or(Ok(()), Err)
}

impl OptimizationModule for RegistryTweakModule {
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
        self.category
    }
    fn requires_reboot(&self) -> bool {
        self.reboot
    }
    fn included_in(&self, profile: ProfileType) -> bool {
        match profile {
            ProfileType::Basic => self.in_basic,
            ProfileType::Full => self.in_full,
            ProfileType::Custom => true,
        }
    }
    fn check(&self, ctx: &ModuleContext) -> OptResult<()> {
        match &self.check {
            Some(f) => f(ctx),
            None => Ok(()),
        }
    }
    fn is_applied(&self, ctx: &ModuleContext) -> OptResult<bool> {
        let targets = (self.targets)(ctx)?;
        if targets.is_empty() {
            return Ok(false);
        }
        targets_applied(ctx.registry.as_ref(), &targets)
    }
    fn backup(&self, ctx: &ModuleContext) -> OptResult<Vec<BackupEntry>> {
        backup_targets(ctx.registry.as_ref(), &(self.targets)(ctx)?)
    }
    fn apply(&self, ctx: &ModuleContext) -> OptResult<()> {
        let targets = (self.targets)(ctx)?;
        if targets.is_empty() {
            return Err(OptError::NotApplicable("nothing to change on this system".into()));
        }
        for t in &targets {
            ctx.registry.write(t.hive, &t.path, &t.name, &t.value)?;
        }
        Ok(())
    }
    fn revert(&self, ctx: &ModuleContext, entries: &[BackupEntry]) -> OptResult<()> {
        revert_registry_entries(ctx.registry.as_ref(), entries)
    }
}
