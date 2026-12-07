use std::path::PathBuf;
use std::time::{Duration, Instant};

use deviceforge_application::{
    DashboardData, DeviceDetails, DeviceSummary, ProtocolInfo, SaharaResult, ToolStatus,
    VerifyResult,
};
use deviceforge_core::firmware::FirmwareInfo;
use deviceforge_diagnostics::SystemReport;
use deviceforge_operations::FlashPlan;
use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, State};

use crate::jobs::{spawn_job, JobView};
use crate::state::{AppState, PendingErase, PendingFlash};

const CONFIRMATION_TTL: Duration = Duration::from_secs(600);

#[derive(Debug, Clone, Serialize)]
pub struct PreparedFlash {
    pub token: String,
    pub plan: FlashPlan,
    pub device: DeviceSummary,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PreparedErase {
    pub token: String,
    pub partition: String,
    pub device: DeviceSummary,
    pub warnings: Vec<String>,
}

#[tauri::command]
pub fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[tauri::command]
pub async fn get_dashboard(state: State<'_, AppState>) -> Result<DashboardData, String> {
    let service = state.service.clone();
    blocking(move || service.dashboard().map_err(err)).await
}

#[tauri::command]
pub async fn scan_devices(state: State<'_, AppState>) -> Result<Vec<DeviceSummary>, String> {
    let service = state.service.clone();
    blocking(move || service.devices().map_err(err)).await
}

#[tauri::command]
pub async fn scan_all_usb(
    state: State<'_, AppState>,
) -> Result<Vec<deviceforge_application::RawUsbDevice>, String> {
    let service = state.service.clone();
    blocking(move || service.all_usb_devices().map_err(err)).await
}

#[tauri::command]
pub async fn get_device_details(
    state: State<'_, AppState>,
    id: String,
) -> Result<DeviceDetails, String> {
    let service = state.service.clone();
    blocking(move || service.device_details(&id).map_err(err)).await
}

#[tauri::command]
pub fn list_protocols(state: State<'_, AppState>) -> Vec<ProtocolInfo> {
    state.service.protocols()
}

#[tauri::command]
pub async fn get_doctor(state: State<'_, AppState>) -> Result<SystemReport, String> {
    let service = state.service.clone();
    blocking(move || Ok(service.doctor())).await
}

#[tauri::command]
pub async fn inspect_firmware(path: String) -> Result<FirmwareInfo, String> {
    blocking(move || deviceforge_core::firmware::inspect(PathBuf::from(path), true).map_err(err))
        .await
}

#[tauri::command]
pub async fn verify_firmware(
    state: State<'_, AppState>,
    path: String,
    sha256: String,
) -> Result<VerifyResult, String> {
    let service = state.service.clone();
    blocking(move || {
        service
            .verify_firmware(&PathBuf::from(path), &sha256)
            .map_err(err)
    })
    .await
}

#[tauri::command]
pub async fn export_evidence(state: State<'_, AppState>, path: String) -> Result<String, String> {
    let service = state.service.clone();
    blocking(move || {
        let path = PathBuf::from(path);
        service.evidence(&path).map_err(err)?;
        Ok(path.display().to_string())
    })
    .await
}

#[tauri::command]
pub async fn get_tools(state: State<'_, AppState>) -> Result<ToolStatus, String> {
    let service = state.service.clone();
    blocking(move || Ok(service.tools())).await
}

#[tauri::command]
pub async fn start_adb_server(state: State<'_, AppState>) -> Result<String, String> {
    let service = state.service.clone();
    blocking(move || service.start_adb_server().map_err(err)).await
}

#[tauri::command]
pub async fn list_adb_devices(
    state: State<'_, AppState>,
) -> Result<Vec<deviceforge_adb::AdbDevice>, String> {
    let service = state.service.clone();
    blocking(move || service.adb_devices().map_err(err)).await
}

#[tauri::command]
pub async fn adb_connect(state: State<'_, AppState>, address: String) -> Result<String, String> {
    let service = state.service.clone();
    blocking(move || service.adb_connect(&address).map_err(err)).await
}

#[tauri::command]
pub async fn adb_disconnect(state: State<'_, AppState>, address: String) -> Result<(), String> {
    let service = state.service.clone();
    blocking(move || service.adb_disconnect(&address).map_err(err)).await
}

#[tauri::command]
pub async fn prepare_flash(
    state: State<'_, AppState>,
    device_id: String,
    partition: String,
    image: String,
) -> Result<PreparedFlash, String> {
    let service = state.service.clone();
    let device_id_for_lookup = device_id.clone();
    let details =
        blocking(move || service.device_details(&device_id_for_lookup).map_err(err)).await?;

    let service = state.service.clone();
    let partition_for_plan = partition.clone();
    let image_path = PathBuf::from(image);
    let plan = blocking(move || {
        service
            .plan_flash(&partition_for_plan, &image_path)
            .map_err(err)
    })
    .await?;

    let token = state.next_token();
    if let Ok(mut pending) = state.pending_flash.lock() {
        pending.retain(|_, operation| operation.created.elapsed() < CONFIRMATION_TTL);
        pending.insert(
            token.clone(),
            PendingFlash {
                plan: plan.clone(),
                serial: details.device.serial.clone(),
                device_id: details.device.id.clone(),
                device_label: details.device.label.clone(),
                created: Instant::now(),
            },
        );
    } else {
        return Err("could not store the pending flash confirmation".into());
    }

    let mut warnings = vec![
        "Model-specific compatibility cannot be verified from a raw image. Confirm that this firmware is intended for the exact device model.".into(),
        "The confirmation token is one-use and expires in 10 minutes.".into(),
    ];
    if details.device.serial.is_none() {
        warnings.push(
            "No serial was exposed by this device. Keep only one fastboot device connected during the operation."
                .into(),
        );
    }

    Ok(PreparedFlash {
        token,
        plan,
        device: details.device,
        warnings,
    })
}

#[tauri::command]
pub fn execute_flash(
    app: AppHandle,
    state: State<'_, AppState>,
    token: String,
) -> Result<String, String> {
    let pending = state
        .pending_flash
        .lock()
        .map_err(|_| "could not read pending flash".to_string())?
        .remove(&token)
        .ok_or_else(|| "unknown or already used flash confirmation".to_string())?;

    if pending.created.elapsed() > CONFIRMATION_TTL {
        return Err("flash confirmation expired; prepare the operation again".into());
    }

    let PendingFlash {
        plan,
        serial,
        device_id,
        device_label,
        ..
    } = pending;
    let title = format!("Flash {}", plan.partition);

    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(device_id),
        "fastboot-flash",
        title,
        device_label,
        true,
        move |service, reporter| {
            let outcome = service
                .flash(serial.as_deref(), plan, reporter.as_ref())
                .map_err(err)?;
            serde_json::to_value(outcome).map_err(err)
        },
    )
}

#[tauri::command]
pub async fn prepare_erase(
    state: State<'_, AppState>,
    device_id: String,
    partition: String,
) -> Result<PreparedErase, String> {
    let service = state.service.clone();
    let details = blocking(move || service.device_details(&device_id).map_err(err)).await?;
    if partition.trim().is_empty() {
        return Err("partition cannot be empty".into());
    }

    let token = state.next_token();
    if let Ok(mut pending) = state.pending_erase.lock() {
        pending.retain(|_, operation| operation.created.elapsed() < CONFIRMATION_TTL);
        pending.insert(
            token.clone(),
            PendingErase {
                serial: details.device.serial.clone(),
                partition: partition.clone(),
                device_id: details.device.id.clone(),
                device_label: details.device.label.clone(),
                created: Instant::now(),
            },
        );
    } else {
        return Err("could not store the pending erase confirmation".into());
    }

    let mut warnings = vec![
        "Erase permanently removes the selected partition.".into(),
        "The confirmation token is one-use and expires in 10 minutes.".into(),
    ];
    if details.device.serial.is_none() {
        warnings.push(
            "No serial was exposed by this device. Keep only one fastboot device connected during the operation."
                .into(),
        );
    }

    Ok(PreparedErase {
        token,
        partition,
        device: details.device,
        warnings,
    })
}

#[tauri::command]
pub fn execute_erase(
    app: AppHandle,
    state: State<'_, AppState>,
    token: String,
) -> Result<String, String> {
    let pending = state
        .pending_erase
        .lock()
        .map_err(|_| "could not read pending erase".to_string())?
        .remove(&token)
        .ok_or_else(|| "unknown or already used erase confirmation".to_string())?;

    if pending.created.elapsed() > CONFIRMATION_TTL {
        return Err("erase confirmation expired; prepare the operation again".into());
    }

    let PendingErase {
        serial,
        partition,
        device_id,
        device_label,
        ..
    } = pending;
    let title = format!("Erase {partition}");

    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(device_id),
        "fastboot-erase",
        title,
        device_label,
        false,
        move |service, reporter| {
            let outcome = service
                .erase(serial.as_deref(), &partition, reporter.as_ref())
                .map_err(err)?;
            serde_json::to_value(outcome).map_err(err)
        },
    )
}

#[tauri::command]
pub fn start_fastboot_getvar(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: Option<String>,
    variable: String,
) -> Result<String, String> {
    let title = format!("getvar {variable}");
    let lock = serial.clone().unwrap_or_else(|| "fastboot".into());
    let device = serial
        .as_deref()
        .map_or_else(|| "fastboot".into(), masked_serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(lock),
        "fastboot-getvar",
        title,
        device,
        false,
        move |service, reporter| {
            let value = service
                .fastboot_getvar(serial.as_deref(), &variable, reporter.as_ref())
                .map_err(err)?;
            Ok(json!({ "variable": variable, "value": value }))
        },
    )
}

#[tauri::command]
pub fn start_fastboot_reboot(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: Option<String>,
    target: Option<String>,
) -> Result<String, String> {
    let device = serial
        .as_deref()
        .map_or_else(|| "fastboot".into(), masked_serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone().unwrap_or_else(|| "fastboot".into())),
        "fastboot-reboot",
        "Reboot fastboot device".into(),
        device,
        false,
        move |service, reporter| {
            service
                .fastboot_reboot(serial.as_deref(), target.as_deref(), reporter.as_ref())
                .map_err(err)?;
            Ok(json!({ "rebooted": true }))
        },
    )
}

#[tauri::command]
pub fn start_adb_info(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: String,
) -> Result<String, String> {
    let device = masked_serial(&serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone()),
        "adb-info",
        "Read ADB device information".into(),
        device,
        false,
        move |service, _reporter| {
            let info = service.adb_info(&serial).map_err(err)?;
            serde_json::to_value(info).map_err(err)
        },
    )
}

#[tauri::command]
pub fn start_adb_shell(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: String,
    command: String,
) -> Result<String, String> {
    let device = masked_serial(&serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone()),
        "adb-shell",
        format!("Shell: {command}"),
        device,
        false,
        move |service, _reporter| {
            let output = service.adb_shell(&serial, &command).map_err(err)?;
            serde_json::to_value(output).map_err(err)
        },
    )
}

#[tauri::command]
pub fn start_adb_push(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: String,
    local: String,
    remote: String,
) -> Result<String, String> {
    let device = masked_serial(&serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone()),
        "adb-push",
        format!("Push to {remote}"),
        device,
        true,
        move |service, reporter| {
            service
                .adb_push(&serial, &PathBuf::from(local), &remote, reporter.as_ref())
                .map_err(err)?;
            Ok(json!({ "pushed": true, "remote": remote }))
        },
    )
}

#[tauri::command]
pub fn start_adb_pull(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: String,
    remote: String,
    local: String,
) -> Result<String, String> {
    let device = masked_serial(&serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone()),
        "adb-pull",
        format!("Pull {remote}"),
        device,
        true,
        move |service, reporter| {
            service
                .adb_pull(&serial, &remote, &PathBuf::from(local), reporter.as_ref())
                .map_err(err)?;
            Ok(json!({ "pulled": true, "remote": remote }))
        },
    )
}

#[tauri::command]
pub fn start_adb_reboot(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: String,
    target: Option<String>,
) -> Result<String, String> {
    let device = masked_serial(&serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone()),
        "adb-reboot",
        "Reboot ADB device".into(),
        device,
        false,
        move |service, _reporter| {
            service
                .adb_reboot(&serial, target.as_deref())
                .map_err(err)?;
            Ok(json!({ "rebooted": true }))
        },
    )
}

#[tauri::command]
pub fn start_mtk_handshake(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: Option<String>,
) -> Result<String, String> {
    let device = serial
        .as_deref()
        .map_or_else(|| "mtk-brom".into(), masked_serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone().unwrap_or_else(|| "mtk-brom".into())),
        "mtk-handshake",
        "MediaTek BROM handshake".into(),
        device,
        false,
        move |service, _reporter| {
            let result = service.mtk_handshake(serial.as_deref()).map_err(err)?;
            serde_json::to_value(result).map_err(err)
        },
    )
}

#[tauri::command]
pub fn start_edl_hello(
    app: AppHandle,
    state: State<'_, AppState>,
    serial: Option<String>,
) -> Result<String, String> {
    let device = serial
        .as_deref()
        .map_or_else(|| "qualcomm-edl".into(), masked_serial);
    spawn_job(
        app,
        state.jobs.clone(),
        state.service.clone(),
        state.locks.clone(),
        Some(serial.clone().unwrap_or_else(|| "qualcomm-edl".into())),
        "edl-hello",
        "Qualcomm Sahara hello".into(),
        device,
        false,
        move |service, _reporter| {
            let result: SaharaResult = service.edl_hello(serial.as_deref()).map_err(err)?;
            serde_json::to_value(result).map_err(err)
        },
    )
}

#[tauri::command]
pub fn list_jobs(state: State<'_, AppState>) -> Vec<JobView> {
    state.jobs.list()
}

#[tauri::command]
pub fn cancel_job(state: State<'_, AppState>, id: String) -> bool {
    state.jobs.cancel(&id)
}

async fn blocking<T, F>(task: F) -> Result<T, String>
where
    T: Send + 'static,
    F: FnOnce() -> Result<T, String> + Send + 'static,
{
    match tauri::async_runtime::spawn_blocking(task).await {
        Ok(result) => result,
        Err(error) => Err(format!("background task failed: {error}")),
    }
}

fn err(error: impl std::fmt::Display) -> String {
    error.to_string()
}

/// Masks a serial for job labels. The raw serial never appears in the UI.
fn masked_serial(serial: &str) -> String {
    let characters: Vec<char> = serial.chars().collect();
    if characters.len() <= 4 {
        return "••••".into();
    }
    let tail: String = characters[characters.len() - 4..].iter().collect();
    format!("•••• {tail}")
}

#[cfg(test)]
mod tests {
    use super::masked_serial;

    #[test]
    fn serials_are_masked_in_job_labels() {
        assert_eq!(masked_serial("R58M123ABC"), "•••• 3ABC");
        assert_eq!(masked_serial("ABCD"), "••••");
        assert_eq!(masked_serial(""), "••••");
    }
}
