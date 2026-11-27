//! In-memory `RegistryPort` used by unit tests (and as a harmless stand-in
//! when the core is built on non-Windows hosts). Case-insensitive like Windows.

use crate::domain::{Hive, OptResult, RegValueData, RegistryPort};
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Default)]
pub struct InMemoryRegistry {
    // key: (hive, lowercase path) -> (lowercase name -> value)
    keys: Mutex<BTreeMap<(Hive, String), BTreeMap<String, RegValueData>>>,
    // original-case segment names for subkey enumeration
    names: Mutex<BTreeMap<(Hive, String), String>>,
}

fn norm(p: &str) -> String {
    p.trim_matches('\\').to_lowercase()
}

impl InMemoryRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    fn ensure_chain(&self, hive: Hive, path: &str) {
        let mut keys = self.keys.lock().unwrap();
        let mut names = self.names.lock().unwrap();
        let mut acc = String::new();
        for seg in path.trim_matches('\\').split('\\') {
            if !acc.is_empty() {
                acc.push('\\');
            }
            acc.push_str(seg);
            let k = (hive, acc.to_lowercase());
            keys.entry(k.clone()).or_default();
            names.entry(k).or_insert_with(|| seg.to_string());
        }
    }

    pub fn value_count(&self) -> usize {
        self.keys.lock().unwrap().values().map(|v| v.len()).sum()
    }
}

impl RegistryPort for InMemoryRegistry {
    fn read(&self, hive: Hive, path: &str, name: &str) -> OptResult<Option<RegValueData>> {
        Ok(self
            .keys
            .lock()
            .unwrap()
            .get(&(hive, norm(path)))
            .and_then(|k| k.get(&name.to_lowercase()).cloned()))
    }

    fn write(&self, hive: Hive, path: &str, name: &str, value: &RegValueData) -> OptResult<()> {
        self.ensure_chain(hive, path);
        self.keys
            .lock()
            .unwrap()
            .get_mut(&(hive, norm(path)))
            .unwrap()
            .insert(name.to_lowercase(), value.clone());
        Ok(())
    }

    fn delete_value(&self, hive: Hive, path: &str, name: &str) -> OptResult<()> {
        if let Some(k) = self.keys.lock().unwrap().get_mut(&(hive, norm(path))) {
            k.remove(&name.to_lowercase());
        }
        Ok(())
    }

    fn key_exists(&self, hive: Hive, path: &str) -> OptResult<bool> {
        Ok(self.keys.lock().unwrap().contains_key(&(hive, norm(path))))
    }

    fn delete_key_if_empty(&self, hive: Hive, path: &str) -> OptResult<()> {
        let p = norm(path);
        let prefix = format!("{p}\\");
        let mut keys = self.keys.lock().unwrap();
        let has_children = keys.keys().any(|(h, k)| *h == hive && k.starts_with(&prefix));
        let empty = keys.get(&(hive, p.clone())).map(|v| v.is_empty()).unwrap_or(false);
        if empty && !has_children {
            keys.remove(&(hive, p.clone()));
            self.names.lock().unwrap().remove(&(hive, p));
        }
        Ok(())
    }

    fn subkeys(&self, hive: Hive, path: &str) -> OptResult<Vec<String>> {
        let p = norm(path);
        let prefix = format!("{p}\\");
        let names = self.names.lock().unwrap();
        Ok(self
            .keys
            .lock()
            .unwrap()
            .keys()
            .filter(|(h, k)| *h == hive && k.starts_with(&prefix) && !k[prefix.len()..].contains('\\'))
            .filter_map(|k| names.get(k).cloned())
            .collect())
    }
}
