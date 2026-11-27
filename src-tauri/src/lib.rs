//! Presentation layer: Tauri app shell + IPC commands.

mod presentation;

use cs2opt_core::infrastructure::{self, runtime::SessionWatcher};
use presentation::state::AppState;
use std::sync::Arc;
use tauri::Manager;

fn init_logging(data_dir: &std::path::Path) {
    let _ = std::fs::create_dir_all(data_dir);
    let mut builder = env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"));
    if let Ok(file) = std::fs::OpenOptions::new().create(true).append(true).open(data_dir.join("cs2-optimizer.log")) {
        builder.target(env_logger::Target::Pipe(Box::new(file)));
    }
    let _ = builder.try_init();
}

pub fn run() {
    let data_dir = infrastructure::default_data_dir();
    init_logging(&data_dir);
    log::info!("CS2 Optimizer starting, data dir {}", data_dir.display());

    tauri::Builder::default()
        .setup(move |app| {
            let service = infrastructure::build_service(data_dir.clone())
                .map(Arc::new)
                .map_err(|e| e.to_string());
            if let Err(e) = &service {
                log::error!("failed to initialise: {e}");
            }
            let watcher = SessionWatcher::start(infrastructure::system_registry());
            app.manage(AppState { service, watcher });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            presentation::commands::get_overview,
            presentation::commands::rescan,
            presentation::commands::apply_profile,
            presentation::commands::apply_custom,
            presentation::commands::restore_all,
            presentation::commands::session_status,
            presentation::commands::open_data_dir,
        ])
        .run(tauri::generate_context!())
        .expect("error while running CS2 Optimizer");
}
