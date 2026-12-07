mod commands;
mod jobs;
mod state;
mod watcher;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use deviceforge_application::ApplicationService;
use tauri::Manager;

use crate::state::AppState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let service = Arc::new(ApplicationService::new(
                shared_config_dir(),
                Duration::from_secs(120),
            )?);
            app.manage(AppState::new(service.clone()));
            watcher::start(app.handle().clone(), service);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_app_version,
            commands::get_dashboard,
            commands::scan_devices,
            commands::scan_all_usb,
            commands::get_device_details,
            commands::list_protocols,
            commands::get_doctor,
            commands::inspect_firmware,
            commands::verify_firmware,
            commands::export_evidence,
            commands::get_tools,
            commands::start_adb_server,
            commands::list_adb_devices,
            commands::adb_connect,
            commands::adb_disconnect,
            commands::prepare_flash,
            commands::execute_flash,
            commands::prepare_erase,
            commands::execute_erase,
            commands::start_fastboot_getvar,
            commands::start_fastboot_reboot,
            commands::start_adb_info,
            commands::start_adb_shell,
            commands::start_adb_push,
            commands::start_adb_pull,
            commands::start_adb_reboot,
            commands::start_mtk_handshake,
            commands::start_edl_hello,
            commands::list_jobs,
            commands::cancel_job,
        ])
        .run(tauri::generate_context!())
        .expect("error while running DeviceForge");
}

fn shared_config_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("deviceforge")
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/deviceforge")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
            PathBuf::from(path).join("deviceforge")
        } else {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."))
                .join(".config/deviceforge")
        }
    }
}
