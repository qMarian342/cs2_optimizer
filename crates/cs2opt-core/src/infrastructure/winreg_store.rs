//! Windows registry adapter (`winreg`). Reference implementation of `RegistryPort`.
//! Values are read/written raw so they can be restored byte-for-byte.

use crate::domain::{Hive, OptError, OptResult, RegValueData, RegistryPort};
use std::io::ErrorKind;
use winreg::enums::*;
use winreg::{RegKey, RegValue};

pub struct WinRegistry;

fn root(hive: Hive) -> RegKey {
    RegKey::predef(match hive {
        Hive::LocalMachine => HKEY_LOCAL_MACHINE,
        Hive::CurrentUser => HKEY_CURRENT_USER,
    })
}

fn err(hive: Hive, path: &str, e: std::io::Error) -> OptError {
    OptError::registry(format!("{}\\{}", hive.short(), path), e)
}

fn utf16_bytes_to_string(bytes: &[u8]) -> String {
    let words: Vec<u16> = bytes.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
    let end = words.iter().position(|w| *w == 0).unwrap_or(words.len());
    String::from_utf16_lossy(&words[..end])
}

fn string_to_utf16_bytes(s: &str) -> Vec<u8> {
    s.encode_utf16().chain(std::iter::once(0)).flat_map(|w| w.to_le_bytes()).collect()
}

fn reg_type_from_u32(v: u32) -> RegType {
    match v {
        1 => REG_SZ,
        2 => REG_EXPAND_SZ,
        3 => REG_BINARY,
        4 => REG_DWORD,
        5 => REG_DWORD_BIG_ENDIAN,
        6 => REG_LINK,
        7 => REG_MULTI_SZ,
        8 => REG_RESOURCE_LIST,
        9 => REG_FULL_RESOURCE_DESCRIPTOR,
        10 => REG_RESOURCE_REQUIREMENTS_LIST,
        11 => REG_QWORD,
        _ => REG_NONE,
    }
}

pub(crate) fn from_raw(rv: RegValue) -> RegValueData {
    let RegValue { bytes, vtype } = rv;
    match vtype {
        REG_DWORD if bytes.len() >= 4 => {
            RegValueData::Dword(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        }
        REG_QWORD if bytes.len() >= 8 => {
            let mut b = [0u8; 8];
            b.copy_from_slice(&bytes[..8]);
            RegValueData::Qword(u64::from_le_bytes(b))
        }
        REG_SZ => RegValueData::String(utf16_bytes_to_string(&bytes)),
        REG_EXPAND_SZ => RegValueData::ExpandString(utf16_bytes_to_string(&bytes)),
        REG_BINARY => RegValueData::Binary(bytes),
        other => RegValueData::Raw { vtype: other as u32, bytes },
    }
}

pub(crate) fn to_raw(v: &RegValueData) -> RegValue {
    match v {
        RegValueData::Dword(d) => RegValue { bytes: d.to_le_bytes().to_vec(), vtype: REG_DWORD },
        RegValueData::Qword(q) => RegValue { bytes: q.to_le_bytes().to_vec(), vtype: REG_QWORD },
        RegValueData::String(s) => RegValue { bytes: string_to_utf16_bytes(s), vtype: REG_SZ },
        RegValueData::ExpandString(s) => RegValue { bytes: string_to_utf16_bytes(s), vtype: REG_EXPAND_SZ },
        RegValueData::Binary(b) => RegValue { bytes: b.clone(), vtype: REG_BINARY },
        RegValueData::Raw { vtype, bytes } => RegValue { bytes: bytes.clone(), vtype: reg_type_from_u32(*vtype) },
    }
}

impl RegistryPort for WinRegistry {
    fn read(&self, hive: Hive, path: &str, name: &str) -> OptResult<Option<RegValueData>> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(err(hive, path, e)),
        };
        match key.get_raw_value(name) {
            Ok(rv) => Ok(Some(from_raw(rv))),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => Err(err(hive, path, e)),
        }
    }

    fn write(&self, hive: Hive, path: &str, name: &str, value: &RegValueData) -> OptResult<()> {
        let (key, _) = root(hive)
            .create_subkey_with_flags(path, KEY_ALL_ACCESS)
            .map_err(|e| err(hive, path, e))?;
        key.set_raw_value(name, &to_raw(value)).map_err(|e| err(hive, path, e))
    }

    fn delete_value(&self, hive: Hive, path: &str, name: &str) -> OptResult<()> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_SET_VALUE) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(err(hive, path, e)),
        };
        match key.delete_value(name) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
            Err(e) => Err(err(hive, path, e)),
        }
    }

    fn key_exists(&self, hive: Hive, path: &str) -> OptResult<bool> {
        match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(_) => Ok(true),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
            Err(e) => Err(err(hive, path, e)),
        }
    }

    fn delete_key_if_empty(&self, hive: Hive, path: &str) -> OptResult<()> {
        let key = match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => k,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(err(hive, path, e)),
        };
        let info = key.query_info().map_err(|e| err(hive, path, e))?;
        drop(key);
        if info.sub_keys == 0 && info.values == 0 {
            root(hive).delete_subkey(path).map_err(|e| err(hive, path, e))?;
        }
        Ok(())
    }

    fn subkeys(&self, hive: Hive, path: &str) -> OptResult<Vec<String>> {
        match root(hive).open_subkey_with_flags(path, KEY_READ) {
            Ok(k) => Ok(k.enum_keys().filter_map(Result::ok).collect()),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(vec![]),
            Err(e) => Err(err(hive, path, e)),
        }
    }
}
