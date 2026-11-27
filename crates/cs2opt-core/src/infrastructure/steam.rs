//! Steam + CS2 install detection (registry → libraryfolders.vdf → userdata).

use super::vdf;
use crate::domain::{Cs2Install, Hive, RegistryPort};
use std::fs;
use std::path::{Path, PathBuf};

pub const CS2_APPID: &str = "730";
const GAME_DIR: &str = "Counter-Strike Global Offensive";

pub fn steam_root(reg: &dyn RegistryPort) -> Option<PathBuf> {
    let candidates = [
        (Hive::CurrentUser, "Software\\Valve\\Steam", "SteamPath"),
        (Hive::LocalMachine, "SOFTWARE\\WOW6432Node\\Valve\\Steam", "InstallPath"),
        (Hive::LocalMachine, "SOFTWARE\\Valve\\Steam", "InstallPath"),
    ];
    for (hive, path, name) in candidates {
        if let Ok(Some(v)) = reg.read(hive, path, name) {
            if let Some(s) = v.as_str() {
                let p = PathBuf::from(s.replace('/', "\\"));
                if p.exists() {
                    return Some(p);
                }
            }
        }
    }
    let fallback = PathBuf::from(r"C:\Program Files (x86)\Steam");
    fallback.exists().then_some(fallback)
}

/// All Steam library roots (the Steam root is always first).
pub fn library_roots(steam: &Path) -> Vec<PathBuf> {
    let mut libs = vec![steam.to_path_buf()];
    let lf = steam.join("steamapps").join("libraryfolders.vdf");
    if let Ok(src) = fs::read_to_string(lf) {
        if let Ok(root) = vdf::parse(&src) {
            if let Some(vdf::Node::Object(items)) = root.get("libraryfolders") {
                for (_, entry) in items {
                    if let Some(p) = entry.get("path").and_then(|n| n.as_str()) {
                        let pb = PathBuf::from(p.replace("\\\\", "\\"));
                        if !libs.iter().any(|l| l.as_os_str().eq_ignore_ascii_case(pb.as_os_str())) {
                            libs.push(pb);
                        }
                    }
                }
            }
        }
    }
    libs
}

/// Steam3 account folders under userdata that contain CS2 data.
pub fn cs2_user_ids(steam: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    if let Ok(rd) = fs::read_dir(steam.join("userdata")) {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.chars().all(|c| c.is_ascii_digit()) && name != "0" && e.path().join(CS2_APPID).exists() {
                ids.push(name);
            }
        }
    }
    ids.sort();
    ids
}

pub fn detect_cs2(reg: &dyn RegistryPort) -> Option<Cs2Install> {
    let steam = steam_root(reg)?;
    for lib in library_roots(&steam) {
        let game_root = lib.join("steamapps").join("common").join(GAME_DIR);
        let exe = game_root.join("game").join("bin").join("win64").join("cs2.exe");
        if exe.exists() {
            return Some(Cs2Install {
                user_ids: cs2_user_ids(&steam),
                cfg_dir: game_root.join("game").join("csgo").join("cfg"),
                exe_path: exe,
                game_root,
                steam_root: steam,
            });
        }
    }
    None
}

pub fn video_cfg_paths(install: &Cs2Install) -> Vec<PathBuf> {
    install
        .user_ids
        .iter()
        .map(|id| install.steam_root.join("userdata").join(id).join(CS2_APPID).join("local").join("cfg").join("cs2_video.txt"))
        .filter(|p| p.exists())
        .collect()
}

pub fn localconfig_paths(install: &Cs2Install) -> Vec<PathBuf> {
    install
        .user_ids
        .iter()
        .map(|id| install.steam_root.join("userdata").join(id).join("config").join("localconfig.vdf"))
        .filter(|p| p.exists())
        .collect()
}
