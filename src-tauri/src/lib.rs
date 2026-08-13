mod catalog;
mod explorer;
mod ipc;
mod patcher;
mod patch;
mod paths;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            ipc::get_patcher_catalog,
            ipc::get_supported_kmis,
            ipc::run_boot_patch,
            ipc::reveal_in_explorer
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
