use deviceforge_adb::AdbDevice;
use deviceforge_core::{InterfaceDescriptor, ProbeMatch, ServiceMode};
use deviceforge_diagnostics::SystemReport;
use deviceforge_discovery::DeviceMatch;
use deviceforge_mtk::BromHandshake;
use deviceforge_qualcomm::SaharaNegotiation;
use deviceforge_transports::UsbSessionInfo;
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DeviceSummary {
    pub id: String,
    pub location: String,
    pub label: String,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub vendor_id: u16,
    pub product_id: u16,
    /// Raw serial for backend commands. The UI masks it in every rendered path.
    pub serial: Option<String>,
    pub modes: Vec<ServiceMode>,
    pub profile: Option<DeviceMatch>,
    pub protocols: Vec<ProbeMatch>,
    pub interface_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DeviceDetails {
    pub device: DeviceSummary,
    pub interfaces: Vec<InterfaceDescriptor>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProtocolInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub support: String,
    pub validation: String,
    pub capabilities: Vec<&'static str>,
    pub limitations: &'static [&'static str],
}

#[derive(Debug, Clone, Serialize)]
pub struct RawUsbDevice {
    pub id: String,
    pub location: String,
    pub label: String,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub vendor_id: u16,
    pub product_id: u16,
    pub interface_count: usize,
    pub compatible: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardData {
    pub system: SystemReport,
    pub devices: Vec<DeviceSummary>,
    pub adb_devices: Vec<AdbDevice>,
    pub protocols: Vec<ProtocolInfo>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ToolStatus {
    pub adb_path: Option<String>,
    pub adb_version: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VerifyResult {
    pub valid: bool,
    pub expected: String,
    pub actual: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct MtkResult {
    pub info: UsbSessionInfo,
    pub handshake: BromHandshake,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaharaResult {
    pub info: UsbSessionInfo,
    pub negotiation: SaharaNegotiation,
}
