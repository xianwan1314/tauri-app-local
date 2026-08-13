use crate::catalog::PatcherCatalogItem;
use crate::explorer::reveal_in_explorer_blocking;
use crate::patch::{
    collect_supported_kmis_blocking, run_boot_patch_blocking, BootPatchRequest,
    BootPatchResponse,
};
use tauri::AppHandle;

#[tauri::command]
pub fn get_patcher_catalog(app: AppHandle) -> Vec<PatcherCatalogItem> {
    crate::catalog::get_patcher_catalog(app)
}

#[tauri::command]
pub async fn get_supported_kmis(
    app: AppHandle,
    patcher_id: String,
) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || collect_supported_kmis_blocking(app, patcher_id))
        .await
        .map_err(|error| format!("background task failed: {error}"))?
}

#[tauri::command]
pub async fn run_boot_patch(
    app: AppHandle,
    request: BootPatchRequest,
) -> Result<BootPatchResponse, String> {
    tauri::async_runtime::spawn_blocking(move || run_boot_patch_blocking(app, request))
        .await
        .map_err(|error| format!("background task failed: {error}"))?
}

#[tauri::command]
pub async fn reveal_in_explorer(path: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || reveal_in_explorer_blocking(path))
        .await
        .map_err(|error| format!("background task failed: {error}"))?
}
