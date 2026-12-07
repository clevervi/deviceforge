use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use deviceforge_adb::{AdbClient, AdbDevice, ShellOutput};
use deviceforge_core::{firmware, Error, Reporter, Result};
use deviceforge_diagnostics::{collect_evidence, doctor, AdbDeviceInfo, SystemReport};
use deviceforge_discovery::{
    default_registry, discover, DeviceDatabase, DeviceMatch, DiscoveredDevice,
};
use deviceforge_fastboot::{self, FastbootDevice, FastbootInfo};
use deviceforge_mtk::{BromDevice, BromHandshake};
use deviceforge_operations::{
    plan_flash, EraseOutcome, EraseRequest, FlashOutcome, FlashPlan, FlashRequest, FlashService,
};
use deviceforge_qualcomm::SaharaDevice;
use deviceforge_security::{Confirmation, Policy};

use crate::dto::{
    DashboardData, DeviceDetails, DeviceSummary, MtkResult, ProtocolInfo, RawUsbDevice,
    SaharaResult, ToolStatus, VerifyResult,
};

/// Shared use-case layer used by the desktop IPC backend. It is kept
/// independent of Tauri so future clients (including the CLI) can reuse it.
/// It never shells out to `deviceforge.exe`; ADB commands use the official
/// `adb` tool only for starting/checking the local server.
pub struct ApplicationService {
    database: DeviceDatabase,
    registry: deviceforge_core::ProtocolRegistry,
    config_dir: PathBuf,
    timeout: Duration,
}

impl ApplicationService {
    pub fn new(config_dir: PathBuf, timeout: Duration) -> Result<Self> {
        let overlay = config_dir.join("devices.d");
        let database = DeviceDatabase::load_with_overlay(Some(&overlay))?;
        Ok(Self {
            database,
            registry: default_registry(),
            config_dir,
            timeout,
        })
    }

    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    pub fn discover(&self) -> Result<Vec<DiscoveredDevice>> {
        let usb = deviceforge_transports::scan()?;
        Ok(discover(&self.database, &self.registry, usb))
    }

    pub fn devices(&self) -> Result<Vec<DeviceSummary>> {
        Ok(self
            .discover()?
            .iter()
            .filter(|device| device.is_relevant())
            .map(summary_from)
            .collect())
    }

    pub fn device_details(&self, id: &str) -> Result<DeviceDetails> {
        let discovered = self.discover()?;
        let device = discovered
            .iter()
            .find(|device| device.usb.location() == id && device.is_relevant())
            .ok_or_else(|| Error::NotFound(format!("device {id} is no longer connected")))?;

        Ok(DeviceDetails {
            device: summary_from(device),
            interfaces: device.usb.interfaces.clone(),
        })
    }

    /// Raw USB inventory for the advanced diagnostic view. Entries are never
    /// presented as operable devices; `compatible` marks the mobile-relevant
    /// subset. Serial numbers are intentionally omitted.
    pub fn all_usb_devices(&self) -> Result<Vec<RawUsbDevice>> {
        Ok(self
            .discover()?
            .iter()
            .map(|device| RawUsbDevice {
                id: device.usb.location(),
                location: device.usb.location(),
                label: device.usb.label(),
                manufacturer: device.usb.manufacturer.clone(),
                product: device.usb.product.clone(),
                vendor_id: device.usb.vendor_id,
                product_id: device.usb.product_id,
                interface_count: device.usb.interfaces.len(),
                compatible: device.is_relevant(),
            })
            .collect())
    }

    #[must_use]
    pub fn protocols(&self) -> Vec<ProtocolInfo> {
        self.registry
            .metadata()
            .map(|metadata| ProtocolInfo {
                id: metadata.id.as_str(),
                name: metadata.name,
                description: metadata.description,
                support: metadata.support.to_string(),
                validation: metadata.validation.to_string(),
                capabilities: metadata
                    .capabilities
                    .iter()
                    .map(|capability| capability.label())
                    .collect(),
                limitations: metadata.limitations,
            })
            .collect()
    }

    pub fn dashboard(&self) -> Result<DashboardData> {
        let devices = self.devices()?;
        let mut system = doctor(&self.database, &self.config_dir);
        system.usb_devices = Some(devices.len());
        let adb_devices = self.adb_devices().unwrap_or_default();

        Ok(DashboardData {
            system,
            devices,
            adb_devices,
            protocols: self.protocols(),
        })
    }

    /// Environment report with the USB count restricted to devices relevant to
    /// DeviceForge. Host hardware is still inspected by the raw diagnostics
    /// crate for transport failure reporting, but it is not presented as a
    /// mobile device.
    #[must_use]
    pub fn doctor(&self) -> SystemReport {
        let mut report = doctor(&self.database, &self.config_dir);
        if let Ok(devices) = self.devices() {
            report.usb_devices = Some(devices.len());
        }
        report
    }

    pub fn evidence(&self, output: &Path) -> Result<()> {
        let report = collect_evidence(&self.database, &self.config_dir)?;
        let json = serde_json::to_string_pretty(&report).map_err(|error| {
            Error::Protocol(format!("could not serialize evidence report: {error}"))
        })?;
        if let Some(parent) = output.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        std::fs::write(output, json)?;
        Ok(())
    }

    pub fn firmware_info(&self, path: &Path) -> Result<deviceforge_core::firmware::FirmwareInfo> {
        firmware::inspect(path, true)
    }

    pub fn verify_firmware(&self, path: &Path, expected: &str) -> Result<VerifyResult> {
        let expected: String = expected
            .chars()
            .filter(|character| character.is_ascii_hexdigit())
            .map(|character| character.to_ascii_lowercase())
            .collect();
        if expected.len() != 64 {
            return Err(Error::InvalidInput(
                "SHA-256 must contain 64 hexadecimal characters".into(),
            ));
        }

        let info = firmware::inspect(path, true)?;
        let actual = info.sha256.unwrap_or_default();
        Ok(VerifyResult {
            valid: actual == expected,
            expected,
            actual,
        })
    }

    #[must_use]
    pub fn tools(&self) -> ToolStatus {
        let Some(adb) = find_adb() else {
            return ToolStatus {
                adb_path: None,
                adb_version: None,
                error: Some("adb was not found in PATH or the Android SDK".into()),
            };
        };

        match hidden_command(&adb).arg("version").output() {
            Ok(output) if output.status.success() => {
                let text = String::from_utf8_lossy(&output.stdout);
                let version = text.lines().next().map(str::to_string);
                ToolStatus {
                    adb_path: Some(adb.display().to_string()),
                    adb_version: version,
                    error: None,
                }
            }
            Ok(output) => ToolStatus {
                adb_path: Some(adb.display().to_string()),
                adb_version: None,
                error: Some(String::from_utf8_lossy(&output.stderr).to_string()),
            },
            Err(error) => ToolStatus {
                adb_path: Some(adb.display().to_string()),
                adb_version: None,
                error: Some(error.to_string()),
            },
        }
    }

    /// Starts the official ADB server. This is an explicit user action from
    /// the GUI; no `deviceforge` CLI process is involved.
    pub fn start_adb_server(&self) -> Result<String> {
        let adb = find_adb().ok_or_else(|| {
            Error::NotFound(
                "adb was not found. Install Android Platform Tools or set ANDROID_HOME".into(),
            )
        })?;
        let output = hidden_command(&adb).arg("start-server").output()?;
        let mut text = String::from_utf8_lossy(&output.stdout).to_string();
        text.push_str(&String::from_utf8_lossy(&output.stderr));
        if output.status.success() {
            Ok(text.trim().to_string())
        } else {
            Err(Error::Transport(format!(
                "adb start-server failed: {}",
                text.trim()
            )))
        }
    }

    fn adb(&self) -> Result<AdbClient> {
        Ok(AdbClient::connect()?.with_timeout(self.timeout))
    }

    pub fn adb_devices(&self) -> Result<Vec<AdbDevice>> {
        self.adb()?.devices()
    }

    pub fn adb_info(&self, serial: &str) -> Result<AdbDeviceInfo> {
        deviceforge_diagnostics::read_adb_device_info(&self.adb()?, serial)
    }

    pub fn adb_shell(&self, serial: &str, command: &str) -> Result<ShellOutput> {
        self.adb()?.shell(serial, command)
    }

    pub fn adb_reboot(&self, serial: &str, target: Option<&str>) -> Result<()> {
        self.adb()?.reboot(serial, target)
    }

    pub fn adb_push(
        &self,
        serial: &str,
        local: &Path,
        remote: &str,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        self.adb()?.push(serial, local, remote, reporter)
    }

    pub fn adb_pull(
        &self,
        serial: &str,
        remote: &str,
        local: &Path,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        self.adb()?.pull(serial, remote, local, reporter)
    }

    pub fn adb_connect(&self, address: &str) -> Result<String> {
        self.adb()?.connect_to(address)
    }

    pub fn adb_disconnect(&self, address: &str) -> Result<()> {
        self.adb()?.disconnect(address)
    }

    pub fn fastboot_devices(&self) -> Result<Vec<FastbootInfo>> {
        deviceforge_fastboot::list()
    }

    pub fn fastboot_getvar(
        &self,
        serial: Option<&str>,
        variable: &str,
        reporter: &dyn Reporter,
    ) -> Result<String> {
        let mut device = FastbootDevice::open_with_timeout(serial, self.timeout)?;
        device.fastboot().getvar(variable, reporter)
    }

    pub fn fastboot_reboot(
        &self,
        serial: Option<&str>,
        target: Option<&str>,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        let mut device = FastbootDevice::open_with_timeout(serial, self.timeout)?;
        device.fastboot().reboot(target, reporter)
    }

    pub fn plan_flash(&self, partition: &str, image: &Path) -> Result<FlashPlan> {
        plan_flash(partition, image)
    }

    /// The GUI validates a one-time plan token before calling this method.
    /// Keeping the operation here ensures the CLI and GUI use the same guarded
    /// workflow and the same security policy.
    pub fn flash(
        &self,
        serial: Option<&str>,
        plan: FlashPlan,
        reporter: &dyn Reporter,
    ) -> Result<FlashOutcome> {
        let service = FlashService::new(Policy::default(), reporter);
        service.flash(FlashRequest {
            serial: serial.map(str::to_string),
            plan,
            confirmation: Confirmation::Explicit,
        })
    }

    pub fn erase(
        &self,
        serial: Option<&str>,
        partition: &str,
        reporter: &dyn Reporter,
    ) -> Result<EraseOutcome> {
        let service = FlashService::new(Policy::default(), reporter);
        service.erase(EraseRequest {
            serial: serial.map(str::to_string),
            partition: partition.to_string(),
            confirmation: Confirmation::Explicit,
        })
    }

    pub fn mtk_handshake(&self, serial: Option<&str>) -> Result<MtkResult> {
        let mut device = BromDevice::open_with_timeout(serial, self.timeout)?;
        let info = device.info().clone();
        let handshake: BromHandshake = device.handshake()?;
        Ok(MtkResult { info, handshake })
    }

    pub fn edl_hello(&self, serial: Option<&str>) -> Result<SaharaResult> {
        let mut device = SaharaDevice::open_with_timeout(serial, self.timeout)?;
        let info = device.info().clone();
        let negotiation = device.negotiate()?;
        Ok(SaharaResult { info, negotiation })
    }
}

fn summary_from(device: &DiscoveredDevice) -> DeviceSummary {
    DeviceSummary {
        id: device.usb.location(),
        location: device.usb.location(),
        label: device.usb.label(),
        manufacturer: device.usb.manufacturer.clone(),
        product: device.usb.product.clone(),
        vendor_id: device.usb.vendor_id,
        product_id: device.usb.product_id,
        serial: device.usb.serial_number.clone(),
        modes: device.modes.clone(),
        profile: device.profile.clone().map(|profile: DeviceMatch| profile),
        protocols: device.protocols.clone(),
        interface_count: device.usb.interfaces.len(),
    }
}

/// Locates the official ADB executable without invoking a shell.
#[must_use]
pub fn find_adb() -> Option<PathBuf> {
    let candidates = [
        std::env::var_os("ANDROID_HOME")
            .map(|root| PathBuf::from(root).join("platform-tools/adb.exe")),
        std::env::var_os("ANDROID_SDK_ROOT")
            .map(|root| PathBuf::from(root).join("platform-tools/adb.exe")),
        std::env::var_os("LOCALAPPDATA")
            .map(|root| PathBuf::from(root).join("Android/Sdk/platform-tools/adb.exe")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    if hidden_command(Path::new("adb"))
        .arg("version")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
    {
        return Some(PathBuf::from("adb"));
    }

    None
}

fn hidden_command(program: &Path) -> Command {
    #[allow(unused_mut)]
    let mut command = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn service() -> ApplicationService {
        let directory = tempfile::tempdir().unwrap();
        ApplicationService::new(directory.path().to_path_buf(), Duration::from_secs(5)).unwrap()
    }

    #[test]
    fn exposes_compiled_protocols() {
        let service = service();
        let protocols = service.protocols();
        assert_eq!(protocols.len(), 6);
        assert!(protocols.iter().any(|protocol| protocol.id == "adb"));
        assert!(protocols.iter().any(|protocol| protocol.id == "fastboot"));
        assert!(protocols
            .iter()
            .any(|protocol| protocol.id == "qualcomm-edl"));
    }

    #[test]
    fn inspects_and_verifies_a_boot_image() {
        let service = service();
        let mut file = tempfile::NamedTempFile::new().unwrap();
        file.write_all(b"ANDROID!\0\0\0\0").unwrap();
        file.flush().unwrap();

        let info = service.firmware_info(file.path()).unwrap();
        assert_eq!(info.size, 12);
        let hash = info.sha256.unwrap();
        let verification = service.verify_firmware(file.path(), &hash).unwrap();
        assert!(verification.valid);

        let mismatch = service
            .verify_firmware(file.path(), &"0".repeat(64))
            .unwrap();
        assert!(!mismatch.valid);
    }

    #[test]
    fn rejects_invalid_sha256() {
        let service = service();
        let file = tempfile::NamedTempFile::new().unwrap();
        assert!(service.verify_firmware(file.path(), "abc").is_err());
    }
}
