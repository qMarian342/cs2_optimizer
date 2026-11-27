//! Game-session watcher. Some tweaks only exist while a process is alive:
//! * 0.5 ms timer resolution (NtSetTimerResolution) – held only while cs2.exe runs.
//! * CPU affinity for cs2.exe – Windows has no persistent per-exe affinity setting.
//!
//! The *configuration* for these lives in `HKLM\SOFTWARE\CS2Optimizer\Runtime`
//! and is written by normal, backed-up registry modules. This watcher only
//! reads it, so "Restore Defaults" turns the behaviour off like any other tweak.

use super::{process, timer};
use crate::domain::{Hive, RegValueData, RegistryPort};
use serde::Serialize;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub const RUNTIME_KEY: &str = "SOFTWARE\\CS2Optimizer\\Runtime";
pub const VAL_TIMER: &str = "TimerResolution";
pub const VAL_AFFINITY: &str = "AffinityMask";

#[derive(Debug, Clone, Default, Serialize)]
pub struct SessionStatus {
    pub cs2_running: bool,
    pub pid: Option<u32>,
    pub timer_enabled: bool,
    pub timer_active: bool,
    /// Current system timer resolution in ms.
    pub current_resolution_ms: Option<f64>,
    pub affinity_mask: Option<u64>,
    pub affinity_applied: bool,
    pub last_error: Option<String>,
}

pub struct SessionWatcher {
    status: Arc<Mutex<SessionStatus>>,
}

impl SessionWatcher {
    pub fn start(registry: Arc<dyn RegistryPort>) -> Self {
        let status = Arc::new(Mutex::new(SessionStatus::default()));
        let st = status.clone();
        thread::Builder::new()
            .name("cs2-session-watcher".into())
            .spawn(move || run(registry, st))
            .expect("spawn watcher");
        Self { status }
    }

    pub fn status(&self) -> SessionStatus {
        let mut s = self.status.lock().unwrap().clone();
        s.current_resolution_ms = timer::query_resolution().map(|(_, _, cur)| cur as f64 / 10_000.0);
        s
    }
}

fn read_config(reg: &dyn RegistryPort) -> (bool, Option<u64>) {
    let timer = matches!(reg.read(Hive::LocalMachine, RUNTIME_KEY, VAL_TIMER), Ok(Some(RegValueData::Dword(1))));
    let mask = match reg.read(Hive::LocalMachine, RUNTIME_KEY, VAL_AFFINITY) {
        Ok(Some(RegValueData::Qword(m))) if m != 0 => Some(m),
        _ => None,
    };
    (timer, mask)
}

fn run(reg: Arc<dyn RegistryPort>, status: Arc<Mutex<SessionStatus>>) {
    let mut handled_pid: Option<u32> = None;
    let mut timer_held = false;
    loop {
        let (timer_enabled, mask) = read_config(reg.as_ref());
        let pid = process::find_pids("cs2.exe").into_iter().next();
        let mut err = None;
        let mut affinity_applied = false;

        match pid {
            Some(p) => {
                // Timer: hold while CS2 runs and the tweak is enabled.
                if timer_enabled && !timer_held {
                    match timer::set_resolution(timer::HALF_MS, true) {
                        Ok(_) => timer_held = true,
                        Err(e) => err = Some(e),
                    }
                } else if !timer_enabled && timer_held {
                    let _ = timer::set_resolution(timer::HALF_MS, false);
                    timer_held = false;
                }
                // Affinity: once per new process (and again if config changes).
                if let Some(m) = mask {
                    let already = handled_pid == Some(p) && status.lock().unwrap().affinity_mask == Some(m);
                    if already {
                        affinity_applied = status.lock().unwrap().affinity_applied;
                    } else {
                        // give the game a moment to finish starting its threads
                        thread::sleep(Duration::from_secs(3));
                        match process::set_affinity(p, m) {
                            Ok(()) => affinity_applied = true,
                            Err(e) => err = Some(format!("affinity: {e}")),
                        }
                    }
                }
                handled_pid = Some(p);
            }
            None => {
                if timer_held {
                    let _ = timer::set_resolution(timer::HALF_MS, false);
                    timer_held = false;
                }
                handled_pid = None;
            }
        }

        {
            let mut s = status.lock().unwrap();
            s.cs2_running = pid.is_some();
            s.pid = pid;
            s.timer_enabled = timer_enabled;
            s.timer_active = timer_held;
            s.affinity_mask = mask;
            s.affinity_applied = affinity_applied;
            if err.is_some() || pid.is_none() {
                s.last_error = err;
            }
        }
        thread::sleep(Duration::from_millis(2000));
    }
}
