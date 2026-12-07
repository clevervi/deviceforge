//! Environment and device diagnostics.
//!
//! Diagnostics are read-only. They report what is available and avoid claiming
//! protocol capabilities that are not implemented.

use std::collections::HashMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use deviceforge_adb::{AdbClient, AdbDevice};
use deviceforge_core::{ProbeMatch, Result, ServiceMode};
use deviceforge_discovery::{
    default_registry, discover, DbStats, DeviceDatabase, DeviceMatch, Severity,
};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct AdbStatus {
    pub version: Option<u32>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemReport {
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub usb_devices: Option<usize>,
    pub usb_error: Option<String>,
    pub adb: AdbStatus,
    pub db: DbStats,
    pub db_errors: usize,
    pub config_dir: String,
    pub config_writable: bool,
}

/// Collects a read-only environment report.
#[must_use]
pub fn doctor(database: &DeviceDatabase, config_dir: &Path) -> SystemReport {
    let (usb_devices, usb_error) = match deviceforge_transports::scan() {
        Ok(devices) => (Some(devices.len()), None),
        Err(error) => (None, Some(error.to_string())),
    };

    let adb = match AdbClient::connect().and_then(|client| client.version()) {
        Ok(version) => AdbStatus {
            version: Some(version),
            error: None,
        },
        Err(error) => AdbStatus {
            version: None,
            error: Some(error.to_string()),
        },
    };

    let db = database.stats();
    let db_errors = database
        .validate()
        .iter()
        .filter(|issue| issue.severity == Severity::Error)
        .count();

    SystemReport {
        version: env!("CARGO_PKG_VERSION"),
        os: std::env::consts::OS,
        arch: std::env::consts::ARCH,
        usb_devices,
        usb_error,
        adb,
        db,
        db_errors,
        config_dir: config_dir.display().to_string(),
        config_writable: can_write(config_dir),
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct EvidenceReport {
    pub schema_version: u32,
    pub tool_version: &'static str,
    pub generated_at_unix: u64,
    pub host: HostEvidence,
    pub database: DbStats,
    pub protocols: Vec<ProtocolEvidence>,
    pub usb_devices: Vec<UsbEvidence>,
    pub adb: AdbEvidence,
}

#[derive(Debug, Clone, Serialize)]
pub struct HostEvidence {
    pub os: &'static str,
    pub arch: &'static str,
    pub config_writable: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProtocolEvidence {
    pub id: &'static str,
    pub name: &'static str,
    pub support: String,
    pub validation: String,
    pub capabilities: Vec<&'static str>,
    pub limitations: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct UsbEvidence {
    pub location: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub modes: Vec<ServiceMode>,
    pub profile: Option<DeviceMatch>,
    pub protocols: Vec<ProbeMatch>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdbEvidence {
    pub version: Option<u32>,
    pub error: Option<String>,
    pub devices: Vec<AdbDeviceEvidence>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdbDeviceEvidence {
    pub serial: String,
    pub state: String,
    pub model: Option<String>,
    pub product: Option<String>,
    pub device: Option<String>,
    pub transport_id: Option<String>,
}

/// Builds a JSON-ready report for a hardware validation issue.
///
/// The report intentionally omits USB/ADB serial numbers, IMEI, account data,
/// and the local configuration path. It includes only host capability, phone
/// models/modes relevant to DeviceForge, protocol claims, and ADB state.
pub fn collect_evidence(database: &DeviceDatabase, config_dir: &Path) -> Result<EvidenceReport> {
    let devices = deviceforge_transports::scan()?;
    let registry = default_registry();
    let discovered = discover(database, &registry, devices);

    let usb_devices = discovered
        .into_iter()
        .filter(|device| device.profile.is_some() || !device.protocols.is_empty())
        .map(|device| UsbEvidence {
            location: device.usb.location(),
            vendor_id: device.usb.vendor_id,
            product_id: device.usb.product_id,
            manufacturer: device.usb.manufacturer,
            product: device.usb.product,
            modes: device.modes,
            profile: device.profile,
            protocols: device.protocols,
        })
        .collect();

    let protocols = registry
        .metadata()
        .map(|metadata| ProtocolEvidence {
            id: metadata.id.as_str(),
            name: metadata.name,
            support: metadata.support.to_string(),
            validation: metadata.validation.to_string(),
            capabilities: metadata
                .capabilities
                .iter()
                .map(|capability| capability.label())
                .collect(),
            limitations: metadata.limitations,
        })
        .collect();

    let (adb_version, adb_devices, adb_error) = match AdbClient::connect() {
        Ok(client) => {
            let version = client.version().ok();
            match client.devices() {
                Ok(devices) => (version, devices, None),
                Err(error) => (version, Vec::new(), Some(error.to_string())),
            }
        }
        Err(error) => (None, Vec::new(), Some(error.to_string())),
    };

    Ok(EvidenceReport {
        schema_version: 1,
        tool_version: env!("CARGO_PKG_VERSION"),
        generated_at_unix: SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs(),
        host: HostEvidence {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            config_writable: can_write(config_dir),
        },
        database: database.stats(),
        protocols,
        usb_devices,
        adb: AdbEvidence {
            version: adb_version,
            error: adb_error,
            devices: redact_adb_devices(adb_devices),
        },
    })
}

fn redact_adb_devices(devices: Vec<AdbDevice>) -> Vec<AdbDeviceEvidence> {
    devices
        .into_iter()
        .enumerate()
        .map(|(index, device)| AdbDeviceEvidence {
            serial: format!("<redacted-{}>", index + 1),
            state: device.state,
            model: device.model,
            product: device.product,
            device: device.device,
            transport_id: device.transport_id,
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct AdbDeviceInfo {
    pub serial: String,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
    pub device: Option<String>,
    pub product: Option<String>,
    pub android: Option<String>,
    pub sdk: Option<String>,
    pub abi: Option<String>,
    pub soc_manufacturer: Option<String>,
    pub soc_model: Option<String>,
    pub board: Option<String>,
    pub hardware: Option<String>,
    pub bootloader: Option<String>,
    pub build: Option<String>,
    pub security_patch: Option<String>,
}

impl AdbDeviceInfo {
    #[must_use]
    pub fn soc(&self) -> Option<String> {
        match (&self.soc_manufacturer, &self.soc_model) {
            (Some(manufacturer), Some(model)) => Some(format!("{manufacturer} {model}")),
            (Some(value), None) | (None, Some(value)) => Some(value.clone()),
            (None, None) => None,
        }
    }
}

/// Reads common build properties from an authorized ADB device.
pub fn read_adb_device_info(client: &AdbClient, serial: &str) -> Result<AdbDeviceInfo> {
    let output = client.shell(serial, "getprop")?;
    let properties = parse_getprop(&output.stdout);
    let get = |key: &str| {
        properties
            .get(key)
            .cloned()
            .filter(|value| !value.is_empty())
    };

    Ok(AdbDeviceInfo {
        serial: get("ro.serialno").unwrap_or_else(|| serial.to_string()),
        manufacturer: get("ro.product.manufacturer"),
        model: get("ro.product.model"),
        device: get("ro.product.device"),
        product: get("ro.product.name"),
        android: get("ro.build.version.release"),
        sdk: get("ro.build.version.sdk"),
        abi: get("ro.product.cpu.abi"),
        soc_manufacturer: get("ro.soc.manufacturer"),
        soc_model: get("ro.soc.model"),
        board: get("ro.board.platform"),
        hardware: get("ro.boot.hardware"),
        bootloader: get("ro.bootloader"),
        build: get("ro.build.id"),
        security_patch: get("ro.build.version.security_patch"),
    })
}

/// Parses `getprop` output of the form `[key]: [value]`.
#[must_use]
pub fn parse_getprop(output: &str) -> HashMap<String, String> {
    let mut properties = HashMap::new();
    for line in output.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix('[') else {
            continue;
        };
        let Some((key, rest)) = rest.split_once("]: [") else {
            continue;
        };
        let value = rest.strip_suffix(']').unwrap_or(rest);
        properties.insert(key.to_string(), value.to_string());
    }
    properties
}

/// Lists ADB devices from the local server.
pub fn adb_devices(client: &AdbClient) -> Result<Vec<AdbDevice>> {
    client.devices()
}

fn can_write(directory: &Path) -> bool {
    let result = (|| -> std::io::Result<()> {
        fs::create_dir_all(directory)?;
        let marker = directory.join(".deviceforge-write-test");
        fs::write(&marker, b"ok")?;
        fs::remove_file(marker)?;
        Ok(())
    })();
    result.is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_getprop_output() {
        let output = "[ro.product.manufacturer]: [Google]\n\
                      [ro.product.model]: [Pixel 7]\n\
                      [ro.build.version.sdk]: [34]\n\
                      [not a property]\n";
        let properties = parse_getprop(output);
        assert_eq!(properties["ro.product.manufacturer"], "Google");
        assert_eq!(properties["ro.product.model"], "Pixel 7");
        assert_eq!(properties.len(), 3);
    }

    #[test]
    fn redacts_adb_serial_numbers() {
        let redacted = redact_adb_devices(vec![AdbDevice {
            serial: "R58M123ABC".into(),
            state: "device".into(),
            product: Some("beyond1".into()),
            model: Some("SM_G973F".into()),
            device: Some("beyond1".into()),
            transport_id: Some("3".into()),
        }]);

        assert_eq!(redacted.len(), 1);
        assert_eq!(redacted[0].serial, "<redacted-1>");
        assert_eq!(redacted[0].model.as_deref(), Some("SM_G973F"));
    }

    #[test]
    fn combines_soc_properties() {
        let info = AdbDeviceInfo {
            serial: "X".into(),
            manufacturer: None,
            model: None,
            device: None,
            product: None,
            android: None,
            sdk: None,
            abi: None,
            soc_manufacturer: Some("Qualcomm".into()),
            soc_model: Some("SM8550".into()),
            board: None,
            hardware: None,
            bootloader: None,
            build: None,
            security_patch: None,
        };
        assert_eq!(info.soc().as_deref(), Some("Qualcomm SM8550"));
    }
}
