use crate::patcher::{find_patcher, PatcherFamily, PatcherPreset};
use crate::paths::{build_output_path, resolve_bin_resource};
use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::{Arc, Mutex},
    thread,
};
use tauri::{AppHandle, Emitter, Runtime};

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BootPatchRequest {
    pub patcher_id: String,
    pub boot_path: String,
    pub output_path: String,
    pub superkey: String,
    pub kmi: String,
    pub cmdline: String,
    pub allow_shell: bool,
    pub enable_adbd: bool,
    #[serde(default)]
    pub no_install: bool,
    #[serde(default)]
    pub no_custom_rc: bool,
    pub extra_kptools_arg: String,
    #[serde(default)]
    pub spoof_release: String,
    #[serde(default)]
    pub spoof_version: String,
    #[serde(default)]
    pub keep_verity: bool,
    #[serde(default)]
    pub keep_force_encrypt: bool,
    #[serde(default)]
    pub patch_vbmeta: bool,
    #[serde(default)]
    pub recovery_mode: bool,
    #[serde(default)]
    pub legacy_sar: bool,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootPatchResponse {
    pub success: bool,
    pub exit_code: i32,
    pub log: String,
    pub output_path: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BootPatchLogEvent {
    pub message: String,
}

pub fn collect_supported_kmis_blocking<R: Runtime>(
    app: AppHandle<R>,
    patcher_id: String,
) -> Result<Vec<String>, String> {
    let preset = find_patcher(&patcher_id)
        .ok_or_else(|| "patcher preset not found".to_string())?;

    match preset.family {
        PatcherFamily::WinPatch | PatcherFamily::Magisk => Ok(Vec::new()),
        PatcherFamily::Ksud => {
            let executable_path = resolve_bin_resource(&app, preset.executable_relative_path)
                .ok_or_else(|| {
                    format!(
                        "local executable not found: {}",
                        preset.executable_relative_path
                    )
                })?;

            let mut command = Command::new(executable_path);
            command.arg("supported-kmis");

            #[cfg(target_os = "windows")]
            command.creation_flags(0x08000000);

            let output = command
                .output()
                .map_err(|error| format!("failed to read KMI list: {error}"))?;

            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();

                return Err(if stderr.is_empty() {
                    "failed to read KMI list".to_string()
                } else {
                    stderr
                });
            }

            let stdout = String::from_utf8_lossy(&output.stdout);

            Ok(stdout
                .lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .map(ToOwned::to_owned)
                .collect())
        }
    }
}

fn format_command_preview(executable: &Path, args: &[OsString]) -> String {
    let mut parts = Vec::with_capacity(args.len() + 1);
    parts.push(format!("\"{}\"", executable.display()));

    for arg in args {
        parts.push(format!("\"{}\"", PathBuf::from(arg).display()));
    }

    parts.join(" ")
}

fn append_log(buffer: &Arc<Mutex<String>>, message: &str) {
    if message.is_empty() {
        return;
    }

    if let Ok(mut collected) = buffer.lock() {
        if !collected.is_empty() {
            collected.push('\n');
        }
        collected.push_str(message);
    }
}

fn emit_patch_log<R: Runtime>(
    app: &AppHandle<R>,
    buffer: &Arc<Mutex<String>>,
    message: impl Into<String>,
) {
    let message = message.into();
    append_log(buffer, &message);

    let _ = app.emit(
        "boot-patch-log",
        BootPatchLogEvent {
            message,
        },
    );
}

fn spawn_log_reader<R: Runtime + 'static>(
    app: AppHandle<R>,
    reader: impl std::io::Read + Send + 'static,
    log_buffer: Arc<Mutex<String>>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let mut reader = BufReader::new(reader);
        let mut line = String::new();

        loop {
            line.clear();

            match reader.read_line(&mut line) {
                Ok(0) => break,
                Ok(_) => {
                    let message = line.trim_end_matches(['\r', '\n']).to_string();
                    emit_patch_log(&app, &log_buffer, message);
                }
                Err(error) => {
                    emit_patch_log(&app, &log_buffer, format!("read error: {error}"));
                    break;
                }
            }
        }
    })
}

fn build_command<R: Runtime>(
    app: &AppHandle<R>,
    executable_path: &Path,
    preset: PatcherPreset,
    request: &BootPatchRequest,
    output_path: &Path,
) -> Result<(Command, String), String> {
    let mut args: Vec<OsString> = Vec::new();

    match preset.family {
        PatcherFamily::WinPatch => {
            args.push("--boot".into());
            args.push(request.boot_path.clone().into());
            args.push("--output".into());
            args.push(output_path.as_os_str().to_os_string());

            if !request.superkey.trim().is_empty() {
                args.push("--superkey".into());
                args.push(request.superkey.trim().into());
            }

            if !request.extra_kptools_arg.trim().is_empty() {
                args.push("--kptools-arg".into());
                args.push(request.extra_kptools_arg.trim().into());
            }
        }
        PatcherFamily::Magisk => {
            let apk_path = resolve_bin_resource(&app, preset.apk_relative_path)
                .ok_or_else(|| format!("local apk not found: {}", preset.apk_relative_path))?;

            args.push("--boot".into());
            args.push(request.boot_path.clone().into());
            args.push("--apk".into());
            args.push(apk_path.as_os_str().to_os_string());
            args.push("--output".into());
            args.push(output_path.as_os_str().to_os_string());
            args.push("--force".into());

            if request.keep_verity {
                args.push("--keep-verity".into());
            }

            if request.keep_force_encrypt {
                args.push("--keep-force-encrypt".into());
            }

            if request.patch_vbmeta {
                args.push("--patch-vbmeta".into());
            }

            if request.recovery_mode {
                args.push("--recovery-mode".into());
            }

            if request.legacy_sar {
                args.push("--legacy-sar".into());
            }
        }
        PatcherFamily::Ksud => {
            let output_dir = output_path
                .parent()
                .ok_or_else(|| "output path is missing a parent directory".to_string())?;
            let output_name = output_path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| "output file name is invalid".to_string())?;

            args.push("boot-patch".into());
            args.push("-b".into());
            args.push(request.boot_path.clone().into());
            args.push("-o".into());
            args.push(output_dir.as_os_str().to_os_string());
            args.push("--out-name".into());
            args.push(output_name.into());

            if !request.kmi.trim().is_empty() {
                args.push("--kmi".into());
                args.push(request.kmi.trim().into());
            }

            if !request.cmdline.trim().is_empty() {
                args.push("--cmdline".into());
                args.push(request.cmdline.trim().into());
            }

            if request.allow_shell {
                args.push("--allow-shell".into());
            }

            if request.enable_adbd {
                args.push("--enable-adbd".into());
            }

            if request.no_install {
                args.push("--no-install".into());
            }

            if request.no_custom_rc {
                args.push("--no-custom-rc".into());
            }

            if preset.supports_spoof && !request.spoof_release.trim().is_empty() {
                args.push("--spoof-release".into());
                args.push(request.spoof_release.trim().into());
            }

            if preset.supports_spoof && !request.spoof_version.trim().is_empty() {
                args.push("--spoof-version".into());
                args.push(request.spoof_version.trim().into());
            }
        }
    }

    let mut command = Command::new(executable_path);
    command.args(&args);

    #[cfg(target_os = "windows")]
    command.creation_flags(0x08000000);

    let preview = format_command_preview(executable_path, &args);

    Ok((command, preview))
}

pub fn run_boot_patch_blocking<R: Runtime>(
    app: AppHandle<R>,
    request: BootPatchRequest,
) -> Result<BootPatchResponse, String> {
    let preset = find_patcher(&request.patcher_id)
        .ok_or_else(|| "patcher preset not found".to_string())?;

    let executable_path = resolve_bin_resource(&app, preset.executable_relative_path)
        .ok_or_else(|| format!("local executable not found: {}", preset.executable_relative_path))?;

    let output_path = build_output_path(&request.output_path)?;
    let (mut command, preview) =
        build_command(&app, &executable_path, preset, &request, &output_path)?;
    let log_buffer = Arc::new(Mutex::new(String::new()));

    emit_patch_log(&app, &log_buffer, preview.clone());

    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());

    let mut child = command
        .spawn()
        .map_err(|error| {
            emit_patch_log(
                &app,
                &log_buffer,
                format!("failed to execute patch command: {error}"),
            );
            format!("failed to execute patch command: {error}")
        })?;

    let stdout = child
        .stdout
        .take()
        .ok_or_else(|| "failed to capture stdout".to_string())?;
    let stderr = child
        .stderr
        .take()
        .ok_or_else(|| "failed to capture stderr".to_string())?;

    let stdout_reader = spawn_log_reader(
        app.clone(),
        stdout,
        Arc::clone(&log_buffer),
    );
    let stderr_reader = spawn_log_reader(
        app.clone(),
        stderr,
        Arc::clone(&log_buffer),
    );

    let status = child
        .wait()
        .map_err(|error| format!("failed to wait for patch command: {error}"))?;

    let _ = stdout_reader.join();
    let _ = stderr_reader.join();

    let mut log = log_buffer
        .lock()
        .map(|value| value.trim().to_string())
        .unwrap_or_default();
    let exit_code = status.code().unwrap_or(-1);
    let success = status.success();

    if !success && log.is_empty() {
        log = "patcher returned a non-zero exit code".to_string();
    }

    Ok(BootPatchResponse {
        success,
        exit_code,
        log,
        output_path: output_path.display().to_string(),
    })
}
