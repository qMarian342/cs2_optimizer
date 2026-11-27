//! End-to-end safety test: apply → restore must leave the registry and files
//! exactly as they were. Uses the in-memory registry and a fake command runner.

use cs2opt_core::application::{OptimizerService, ResultStatus, ServiceDeps};
use cs2opt_core::domain::*;
use cs2opt_core::infrastructure::memory_registry::InMemoryRegistry;
use cs2opt_core::infrastructure::modules::catalog;
use std::collections::BTreeSet;
use std::fs;
use std::sync::Arc;

struct OkRunner;
impl CommandRunner for OkRunner {
    fn run(&self, _p: &str, _a: &[&str]) -> OptResult<CommandOutput> {
        Ok(CommandOutput { code: 0, ..Default::default() })
    }
    fn powershell(&self, _s: &str) -> OptResult<CommandOutput> {
        Ok(CommandOutput { code: 0, ..Default::default() })
    }
}

struct FakeScanner(HardwareReport);
impl HardwareScanner for FakeScanner {
    fn scan(&self) -> HardwareReport {
        self.0.clone()
    }
}

const REG_MODULES: &[&str] = &[
    "cpu.cs2_priority",
    "cpu.cs2_affinity",
    "gfx.game_mode",
    "gfx.hags",
    "gfx.fso_cs2",
    "latency.timer_resolution",
    "latency.mmcss",
    "visual.best_performance",
    "net.nagle",
    "net.throttling",
    "gpu.preference",
    "cs2.autoexec",
    "cs2.video",
];

fn snapshot(reg: &InMemoryRegistry, probes: &[(Hive, &str, &str)]) -> Vec<Option<RegValueData>> {
    probes.iter().map(|(h, p, n)| reg.read(*h, p, n).unwrap()).collect()
}

#[test]
fn apply_then_restore_is_lossless() {
    let tmp = tempfile::tempdir().unwrap();
    let data_dir = tmp.path().join("data");
    let steam = tmp.path().join("Steam");
    let game_root = steam.join("steamapps/common/Counter-Strike Global Offensive");
    let cfg_dir = game_root.join("game/csgo/cfg");
    fs::create_dir_all(&cfg_dir).unwrap();
    let video = steam.join("userdata/123/730/local/cfg/cs2_video.txt");
    fs::create_dir_all(video.parent().unwrap()).unwrap();
    let video_src = "\"video.cfg\"\r\n{\r\n\t\"setting.msaa_samples\"\t\t\"4\"\r\n}\r\n";
    fs::write(&video, video_src).unwrap();
    // autoexec does not exist initially → must be deleted on restore.

    let reg = Arc::new(InMemoryRegistry::new());
    // Pre-existing user state that must come back exactly.
    let sp = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Multimedia\\SystemProfile";
    reg.write(Hive::LocalMachine, sp, "SystemResponsiveness", &RegValueData::Dword(20)).unwrap();
    reg.write(Hive::LocalMachine, sp, "NetworkThrottlingIndex", &RegValueData::Dword(10)).unwrap();
    let iface = "SYSTEM\\CurrentControlSet\\Services\\Tcpip\\Parameters\\Interfaces\\{abc}";
    reg.write(Hive::LocalMachine, iface, "DhcpIPAddress", &RegValueData::String("192.168.1.5".into())).unwrap();
    reg.write(Hive::CurrentUser, "Control Panel\\Desktop", "UserPreferencesMask", &RegValueData::Binary(vec![0x9e, 0x1e, 0x07, 0x80, 0x12, 0, 0, 0])).unwrap();
    let before_count = reg.value_count();

    let exe = game_root.join("game/bin/win64/cs2.exe");
    let report = HardwareReport {
        os: "test".into(),
        is_admin: true,
        ram: None,
        cpu: None,
        gpu: None,
        cs2: Some(Cs2Install {
            steam_root: steam.clone(),
            game_root: game_root.clone(),
            exe_path: exe.clone(),
            cfg_dir: cfg_dir.clone(),
            user_ids: vec!["123".into()],
        }),
        warnings: vec![],
    };

    let svc = OptimizerService::new(ServiceDeps {
        registry: reg.clone(),
        runner: Arc::new(OkRunner),
        scanner: Arc::new(FakeScanner(report)),
        modules: catalog(),
        data_dir: data_dir.clone(),
        is_process_running: Arc::new(|_| false),
    })
    .unwrap();

    let probes = [
        (Hive::LocalMachine, sp, "SystemResponsiveness"),
        (Hive::LocalMachine, sp, "NetworkThrottlingIndex"),
        (Hive::LocalMachine, iface, "TcpAckFrequency"),
        (Hive::CurrentUser, "Control Panel\\Desktop", "UserPreferencesMask"),
        (Hive::LocalMachine, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\cs2.exe\\PerfOptions", "CpuPriorityClass"),
    ];
    let before = snapshot(&reg, &probes);

    let mut settings = OptimizationSettings::for_profile(ProfileType::Custom, 400);
    settings.create_restore_point = false;
    settings.affinity_mask = Some(0b1111);
    settings.selected_modules = REG_MODULES.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    let r = svc.apply_custom(settings);
    for res in &r.results {
        assert!(
            matches!(res.status, ResultStatus::Applied),
            "{} -> {:?} {:?}",
            res.id,
            res.status,
            res.message
        );
    }
    assert_eq!(reg.read(Hive::LocalMachine, sp, "SystemResponsiveness").unwrap(), Some(RegValueData::Dword(0)));
    assert_eq!(reg.read(Hive::LocalMachine, iface, "TCPNoDelay").unwrap(), Some(RegValueData::Dword(1)));
    assert!(fs::read_to_string(cfg_dir.join("autoexec.cfg")).unwrap().contains("fps_max \"400\""));
    assert!(fs::read_to_string(&video).unwrap().contains("\"setting.msaa_samples\"\t\t\"2\""));
    assert!(data_dir.join("backup.json").exists());

    // Re-applying must not touch the stored originals.
    let backup_before = fs::read_to_string(data_dir.join("backup.json")).unwrap();
    let mut again = svc.last_settings();
    again.create_restore_point = false;
    let r2 = svc.apply_custom(again);
    assert!(r2.results.iter().all(|x| x.status == ResultStatus::AlreadyApplied), "{:?}", r2.results);
    assert_eq!(fs::read_to_string(data_dir.join("backup.json")).unwrap(), backup_before);

    // Restore
    let rr = svc.restore_all();
    assert!(rr.results.iter().all(|x| x.status == ResultStatus::Reverted), "{:?}", rr.results);
    assert_eq!(snapshot(&reg, &probes), before);
    assert_eq!(reg.value_count(), before_count, "no stray values left behind");
    assert!(!reg.key_exists(Hive::LocalMachine, "SOFTWARE\\CS2Optimizer").unwrap(), "created keys removed");
    assert!(!reg.key_exists(Hive::LocalMachine, "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Image File Execution Options\\cs2.exe").unwrap());
    assert!(!cfg_dir.join("autoexec.cfg").exists());
    assert_eq!(fs::read_to_string(&video).unwrap(), video_src);
}

#[test]
fn refuses_without_admin() {
    let tmp = tempfile::tempdir().unwrap();
    let reg = Arc::new(InMemoryRegistry::new());
    let report = HardwareReport { os: "t".into(), is_admin: false, ram: None, cpu: None, gpu: None, cs2: None, warnings: vec![] };
    let svc = OptimizerService::new(ServiceDeps {
        registry: reg.clone(),
        runner: Arc::new(OkRunner),
        scanner: Arc::new(FakeScanner(report)),
        modules: catalog(),
        data_dir: tmp.path().to_path_buf(),
        is_process_running: Arc::new(|_| false),
    })
    .unwrap();
    let r = svc.apply_profile(ProfileType::Basic, Some(300));
    assert_eq!(r.results.len(), 1);
    assert_eq!(r.results[0].status, ResultStatus::Failed);
    assert_eq!(reg.value_count(), 0);
}
