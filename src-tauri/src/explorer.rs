use std::{path::PathBuf, process::Command};

pub fn reveal_in_explorer_blocking(path: String) -> Result<(), String> {
    let target = PathBuf::from(path);

    #[cfg(target_os = "windows")]
    {
        let mut command = Command::new("explorer.exe");

        if target.is_file() {
            command.arg("/select,").arg(&target);
        } else {
            command.arg(&target);
        }

        command
            .spawn()
            .map_err(|error| format!("failed to open explorer: {error}"))?;

        return Ok(());
    }

    #[allow(unreachable_code)]
    Err("reveal in explorer is only implemented on Windows".to_string())
}
