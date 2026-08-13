use std::{fs, path::PathBuf};
use tauri::{AppHandle, Manager, Runtime};

pub fn current_bin_candidates<R: Runtime>(app: &AppHandle<R>) -> Vec<PathBuf> {
    if cfg!(debug_assertions) {
        return vec![PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join("bin")];
    }

    app.path()
        .resource_dir()
        .map(|resource_dir| vec![resource_dir.join("bin")])
        .unwrap_or_default()
}

pub fn resolve_bin_resource<R: Runtime>(
    app: &AppHandle<R>,
    relative_path: &str,
) -> Option<PathBuf> {
    current_bin_candidates(app)
        .into_iter()
        .map(|root| root.join(relative_path))
        .find(|path| path.exists())
}

pub fn build_output_path(output_path: &str) -> Result<PathBuf, String> {
    let output = PathBuf::from(output_path);

    if output.file_name().is_none() {
        return Err("output path must include a file name".to_string());
    }

    if let Some(parent) = output.parent() {
        fs::create_dir_all(parent)
            .map_err(|error| format!("failed to create output directory: {error}"))?;
    }

    Ok(output)
}
