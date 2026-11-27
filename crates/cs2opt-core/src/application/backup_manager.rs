//! BackupManager – persists the original state of everything we touch.
//!
//! Safety rules:
//! * A module's backup is written to disk (atomically) **before** its first change.
//! * An existing backup is **never overwritten**: re-applying a module keeps the
//!   true originals from the very first run.
//! * A corrupt `backup.json` stops all apply operations (we refuse to change
//!   anything if we cannot guarantee a way back). It is preserved, never deleted.

use crate::domain::{BackupEntry, BackupStore, ModuleBackup, OptError, OptResult};
use chrono::Utc;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub const BACKUP_FILE: &str = "backup.json";

pub struct BackupManager {
    path: PathBuf,
    files_dir: PathBuf,
    store: Mutex<BackupStore>,
    /// Set when backup.json existed but could not be parsed.
    load_error: Option<String>,
}

impl BackupManager {
    pub fn open(data_dir: &Path) -> OptResult<Self> {
        fs::create_dir_all(data_dir)?;
        let files_dir = data_dir.join("files");
        fs::create_dir_all(&files_dir)?;
        let path = data_dir.join(BACKUP_FILE);

        let (store, load_error) = if path.exists() {
            let raw = fs::read_to_string(&path)?;
            match serde_json::from_str::<BackupStore>(&raw) {
                Ok(s) => (s, None),
                Err(e) => {
                    // Keep the damaged file for manual recovery; never overwrite it.
                    let keep = data_dir.join(format!(
                        "backup.corrupt-{}.json",
                        Utc::now().format("%Y%m%d-%H%M%S")
                    ));
                    let _ = fs::copy(&path, &keep);
                    log::error!("backup.json is corrupt ({e}); copy kept at {}", keep.display());
                    (BackupStore::default(), Some(format!("backup.json is corrupt: {e}")))
                }
            }
        } else {
            (BackupStore::default(), None)
        };

        Ok(Self { path, files_dir, store: Mutex::new(store), load_error })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Directory for copies of original files (cfg/vdf backups).
    pub fn files_dir(&self) -> &Path {
        &self.files_dir
    }

    /// Fails if changes must not be made (backup store unusable).
    pub fn ensure_writable(&self) -> OptResult<()> {
        if let Some(e) = &self.load_error {
            return Err(OptError::Precondition(format!(
                "{e}. Refusing to change anything. Fix or remove {} manually.",
                self.path.display()
            )));
        }
        Ok(())
    }

    pub fn has(&self, module_id: &str) -> bool {
        self.store.lock().unwrap().modules.contains_key(module_id)
    }

    pub fn get(&self, module_id: &str) -> Option<ModuleBackup> {
        self.store.lock().unwrap().modules.get(module_id).cloned()
    }

    pub fn is_empty(&self) -> bool {
        self.store.lock().unwrap().modules.is_empty()
    }

    /// Record a module's original state. No-op if a backup already exists.
    /// Returns `true` when a new backup was written.
    pub fn record(
        &self,
        module_id: &str,
        module_name: &str,
        entries: Vec<BackupEntry>,
    ) -> OptResult<bool> {
        self.ensure_writable()?;
        let mut store = self.store.lock().unwrap();
        if store.modules.contains_key(module_id) {
            return Ok(false);
        }
        let mut next = store.clone();
        let seq = next.next_sequence;
        next.next_sequence += 1;
        next.modules.insert(
            module_id.to_string(),
            ModuleBackup {
                module_id: module_id.to_string(),
                module_name: module_name.to_string(),
                created_at: Utc::now(),
                sequence: seq,
                entries,
            },
        );
        // Persist first; only then update memory. If the disk write fails the
        // caller gets an error and must not apply the module.
        self.persist(&next)?;
        *store = next;
        Ok(true)
    }

    /// Add entries for things not yet backed up (e.g. a newly added network
    /// adapter). Entries whose identity already exists are ignored, so true
    /// originals are never replaced. Returns the merged entry list.
    pub fn merge(&self, module_id: &str, entries: Vec<BackupEntry>) -> OptResult<Vec<BackupEntry>> {
        self.ensure_writable()?;
        let mut store = self.store.lock().unwrap();
        let Some(existing) = store.modules.get(module_id) else {
            return Err(OptError::NotFound(format!("backup for {module_id}")));
        };
        let known: std::collections::HashSet<String> =
            existing.entries.iter().map(|e| e.identity()).collect();
        let fresh: Vec<BackupEntry> =
            entries.into_iter().filter(|e| !known.contains(&e.identity())).collect();
        if fresh.is_empty() {
            return Ok(existing.entries.clone());
        }
        let mut next = store.clone();
        let m = next.modules.get_mut(module_id).expect("checked above");
        m.entries.extend(fresh);
        let merged = m.entries.clone();
        self.persist(&next)?;
        *store = next;
        Ok(merged)
    }

    /// Remove a module's backup after a successful revert.
    pub fn remove(&self, module_id: &str) -> OptResult<()> {
        let mut store = self.store.lock().unwrap();
        if !store.modules.contains_key(module_id) {
            return Ok(());
        }
        let mut next = store.clone();
        next.modules.remove(module_id);
        self.persist(&next)?;
        *store = next;
        Ok(())
    }

    /// All backups, newest first (the order they must be reverted in).
    pub fn restore_order(&self) -> Vec<ModuleBackup> {
        let store = self.store.lock().unwrap();
        let mut v: Vec<ModuleBackup> = store.modules.values().cloned().collect();
        v.sort_by_key(|b| std::cmp::Reverse(b.sequence));
        v
    }

    /// Atomic write: tmp file + fsync + rename, keeping the previous version as `.prev`.
    fn persist(&self, store: &BackupStore) -> OptResult<()> {
        let json = serde_json::to_string_pretty(store)?;
        let tmp = self.path.with_extension("json.tmp");
        {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(json.as_bytes())?;
            f.sync_all()?;
        }
        if self.path.exists() {
            let _ = fs::copy(&self.path, self.path.with_extension("json.prev"));
        }
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{Hive, RegValueData};

    fn entry() -> BackupEntry {
        BackupEntry::Registry {
            hive: Hive::LocalMachine,
            path: "SOFTWARE\\X".into(),
            name: "V".into(),
            original: Some(RegValueData::Dword(20)),
        }
    }

    #[test]
    fn record_never_overwrites_and_persists() {
        let dir = tempfile::tempdir().unwrap();
        let bm = BackupManager::open(dir.path()).unwrap();
        assert!(bm.record("m1", "M1", vec![entry()]).unwrap());
        // Second record must be ignored (true originals preserved).
        assert!(!bm.record("m1", "M1", vec![]).unwrap());
        assert_eq!(bm.get("m1").unwrap().entries.len(), 1);

        let reopened = BackupManager::open(dir.path()).unwrap();
        assert_eq!(reopened.get("m1").unwrap().entries, vec![entry()]);
    }

    #[test]
    fn restore_order_is_reverse() {
        let dir = tempfile::tempdir().unwrap();
        let bm = BackupManager::open(dir.path()).unwrap();
        bm.record("a", "A", vec![]).unwrap();
        bm.record("b", "B", vec![]).unwrap();
        bm.record("c", "C", vec![]).unwrap();
        let ids: Vec<_> = bm.restore_order().into_iter().map(|b| b.module_id).collect();
        assert_eq!(ids, vec!["c", "b", "a"]);
        bm.remove("b").unwrap();
        assert!(!BackupManager::open(dir.path()).unwrap().has("b"));
    }

    #[test]
    fn merge_keeps_originals_and_adds_new() {
        let dir = tempfile::tempdir().unwrap();
        let bm = BackupManager::open(dir.path()).unwrap();
        bm.record("m", "M", vec![entry()]).unwrap();
        let changed = BackupEntry::Registry {
            hive: Hive::LocalMachine,
            path: "SOFTWARE\\X".into(),
            name: "V".into(),
            original: Some(RegValueData::Dword(999)), // already-modified value
        };
        let new_one = BackupEntry::Registry {
            hive: Hive::LocalMachine,
            path: "SOFTWARE\\Y".into(),
            name: "V".into(),
            original: None,
        };
        let merged = bm.merge("m", vec![changed, new_one.clone()]).unwrap();
        assert_eq!(merged, vec![entry(), new_one]);
    }

    #[test]
    fn corrupt_file_blocks_changes() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join(BACKUP_FILE), "{ not json").unwrap();
        let bm = BackupManager::open(dir.path()).unwrap();
        assert!(bm.ensure_writable().is_err());
        assert!(bm.record("x", "X", vec![]).is_err());
        // Original corrupt file is untouched.
        assert_eq!(fs::read_to_string(dir.path().join(BACKUP_FILE)).unwrap(), "{ not json");
    }
}
