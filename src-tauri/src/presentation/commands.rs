//! IPC commands. Every operation runs on a blocking worker so the UI never freezes.

use super::dto::{CustomRequest, Overview};
use super::state::AppState;
use cs2opt_core::application::OperationReport;
use cs2opt_core::domain::{OptimizationSettings, ProfileType};
use cs2opt_core::infrastructure::runtime::SessionStatus;
use cs2opt_core::OptimizerService;
use std::sync::Arc;
use tauri::State;

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(|e| e.to_string())
}

fn overview(svc: &OptimizerService) -> Overview {
    Overview {
        hardware: svc.hardware(),
        modules: svc.module_statuses(),
        suggested_fps_max: svc.suggested_fps_max(),
        last_settings: svc.last_settings(),
        backup_path: svc.backup_path(),
        data_dir: svc.data_dir().display().to_string(),
    }
}

#[tauri::command]
pub async fn get_overview(state: State<'_, AppState>) -> Result<Overview, String> {
    let svc = state.svc()?;
    blocking(move || overview(&svc)).await
}

#[tauri::command]
pub async fn rescan(state: State<'_, AppState>) -> Result<Overview, String> {
    let svc = state.svc()?;
    blocking(move || {
        svc.scan();
        overview(&svc)
    })
    .await
}

#[tauri::command]
pub async fn apply_profile(
    state: State<'_, AppState>,
    profile: ProfileType,
    fps_max: Option<u32>,
) -> Result<OperationReport, String> {
    if profile == ProfileType::Custom {
        return Err("use apply_custom for Custom mode".into());
    }
    let svc = state.svc()?;
    blocking(move || svc.apply_profile(profile, fps_max)).await
}

#[tauri::command]
pub async fn apply_custom(state: State<'_, AppState>, request: CustomRequest) -> Result<OperationReport, String> {
    let svc: Arc<OptimizerService> = state.svc()?;
    blocking(move || {
        let hw = svc.hardware();
        let mask = hw
            .cpu
            .as_ref()
            .map(|c| c.mask_for_cores(&request.affinity_cores))
            .filter(|m| *m != 0 && !request.affinity_cores.is_empty());
        let mut settings = OptimizationSettings::for_profile(ProfileType::Custom, request.fps_max);
        settings.affinity_mask = mask;
        settings.video_preset = request.video_preset;
        settings.create_restore_point = request.create_restore_point;
        settings.selected_modules = request.selected_modules.into_iter().collect();
        svc.apply_custom(settings)
    })
    .await
}

#[tauri::command]
pub async fn restore_all(state: State<'_, AppState>) -> Result<OperationReport, String> {
    let svc = state.svc()?;
    blocking(move || svc.restore_all()).await
}

#[tauri::command]
pub fn session_status(state: State<'_, AppState>) -> SessionStatus {
    state.watcher.status()
}

#[tauri::command]
pub fn open_data_dir(state: State<'_, AppState>) -> Result<(), String> {
    let svc = state.svc()?;
    std::process::Command::new("explorer.exe")
        .arg(svc.data_dir())
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}
