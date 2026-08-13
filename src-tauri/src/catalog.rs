use crate::patcher::{PatcherFamily, PATCHERS};
use crate::paths::resolve_bin_resource;
use serde::Serialize;
use tauri::AppHandle;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PatcherCatalogItem {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub executable_path: Option<String>,
    pub apk_path: Option<String>,
    pub apk_name: Option<String>,
    pub supports_spoof: bool,
}

pub fn get_patcher_catalog(app: AppHandle) -> Vec<PatcherCatalogItem> {
    PATCHERS
        .iter()
        .map(|item| {
            let executable_path = resolve_bin_resource(&app, item.executable_relative_path);
            let apk_path = resolve_bin_resource(&app, item.apk_relative_path);
            let available = match item.family {
                PatcherFamily::Magisk => executable_path.is_some() && apk_path.is_some(),
                PatcherFamily::Ksud | PatcherFamily::WinPatch => executable_path.is_some(),
            };

            PatcherCatalogItem {
                id: item.id.to_string(),
                name: item.name.to_string(),
                available,
                executable_path: executable_path
                    .as_ref()
                    .map(|path| path.display().to_string()),
                apk_name: apk_path
                    .as_ref()
                    .and_then(|path| path.file_name())
                    .map(|name| name.to_string_lossy().to_string()),
                apk_path: apk_path.as_ref().map(|path| path.display().to_string()),
                supports_spoof: item.supports_spoof,
            }
        })
        .collect()
}
