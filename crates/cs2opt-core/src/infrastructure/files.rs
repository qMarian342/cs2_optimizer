//! File backup helpers: copy the original next to backup.json before any edit.

use crate::domain::{BackupEntry, OptError, OptResult};
use std::fs;
use std::path::{Path, PathBuf};

fn fnv1a(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.to_lowercase().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Copy `path` (if it exists) into `<data_dir>/files/` and describe how to restore it.
pub fn backup_file(data_dir: &Path, path: &Path) -> OptResult<BackupEntry> {
    if !path.exists() {
        return Ok(BackupEntry::File { path: path.to_path_buf(), backup_copy: None });
    }
    let dir = data_dir.join("files");
    fs::create_dir_all(&dir)?;
    let fname = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    let dest = dir.join(format!("{:016x}-{fname}.orig", fnv1a(&path.display().to_string())));
    // Never overwrite an existing original copy.
    if !dest.exists() {
        fs::copy(path, &dest)?;
    }
    Ok(BackupEntry::File { path: path.to_path_buf(), backup_copy: Some(dest) })
}

/// Restore a `BackupEntry::File`.
pub fn restore_file(path: &Path, backup_copy: &Option<PathBuf>) -> OptResult<()> {
    match backup_copy {
        Some(copy) => {
            if !copy.exists() {
                return Err(OptError::NotFound(format!("backup copy {}", copy.display())));
            }
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(copy, path)?;
        }
        None => {
            if path.exists() {
                fs::remove_file(path)?;
            }
        }
    }
    Ok(())
}

/// Revert every `File` entry in a list.
pub fn restore_file_entries(entries: &[BackupEntry]) -> OptResult<()> {
    let mut first_err = None;
    for e in entries {
        if let BackupEntry::File { path, backup_copy } = e {
            if let Err(err) = restore_file(path, backup_copy) {
                first_err.get_or_insert(err);
            }
        }
    }
    first_err.map_or(Ok(()), Err)
}

/// Write via temp file + rename so a crash never leaves a half-written config.
pub fn write_atomic(path: &Path, content: &str) -> OptResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("cs2opt.tmp");
    fs::write(&tmp, content)?;
    fs::rename(&tmp, path)?;
    Ok(())
}
