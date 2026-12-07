use std::sync::Arc;
use std::time::Duration;

use deviceforge_application::ApplicationService;
use serde::Serialize;
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Serialize)]
struct DevicesChanged {
    usb: usize,
    adb: usize,
}

/// Watches USB topology and the official ADB server through the real
/// application service. Polling is a portable fallback around nusb; no
/// synthetic devices are ever produced. The payload carries counts only.
pub fn start(app: AppHandle, service: Arc<ApplicationService>) {
    std::thread::spawn(move || {
        let mut previous_usb = String::new();
        let mut previous_adb = String::new();
        loop {
            let mut changed = false;
            let mut usb_count = 0;
            let mut adb_count = 0;

            if let Ok(devices) = service.devices() {
                usb_count = devices.len();
                let signature = devices
                    .iter()
                    .map(|device| {
                        format!(
                            "{}|{:04x}:{:04x}|{}|{}",
                            device.id,
                            device.vendor_id,
                            device.product_id,
                            device.label,
                            device
                                .modes
                                .iter()
                                .map(ToString::to_string)
                                .collect::<Vec<_>>()
                                .join(",")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(";");
                if signature != previous_usb {
                    previous_usb = signature;
                    changed = true;
                }
            }

            let adb_signature = match service.adb_devices() {
                Ok(devices) => {
                    adb_count = devices.len();
                    devices
                        .iter()
                        .map(|device| {
                            format!(
                                "{}|{}|{}|{}",
                                device.serial,
                                device.state,
                                device.model.as_deref().unwrap_or(""),
                                device.product.as_deref().unwrap_or("")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join(";")
                }
                Err(_) => String::new(),
            };
            if adb_signature != previous_adb {
                previous_adb = adb_signature;
                changed = true;
            }

            if changed {
                let _ = app.emit(
                    "devices://changed",
                    DevicesChanged {
                        usb: usb_count,
                        adb: adb_count,
                    },
                );
            }

            std::thread::sleep(Duration::from_secs(2));
        }
    });
}
