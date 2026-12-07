use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// USB vendor and product identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct UsbId {
    pub vendor: u16,
    pub product: u16,
}

impl UsbId {
    #[must_use]
    pub const fn new(vendor: u16, product: u16) -> Self {
        Self { vendor, product }
    }
}

impl fmt::Display for UsbId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:04x}:{:04x}", self.vendor, self.product)
    }
}

impl FromStr for UsbId {
    type Err = Error;

    fn from_str(value: &str) -> Result<Self> {
        let (vendor, product) = value.split_once(':').ok_or_else(|| {
            Error::InvalidInput(format!("invalid USB id '{value}'; expected vid:pid"))
        })?;
        Ok(Self {
            vendor: parse_u16(vendor)?,
            product: parse_u16(product)?,
        })
    }
}

fn parse_u16(value: &str) -> Result<u16> {
    let value = value.trim();
    let value = value
        .strip_prefix("0x")
        .or_else(|| value.strip_prefix("0X"))
        .unwrap_or(value);
    u16::from_str_radix(value, 16)
        .map_err(|_| Error::InvalidInput(format!("invalid hexadecimal value '{value}'")))
}

/// Protocol or service mode exposed by a device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ServiceMode {
    Adb,
    Fastboot,
    Download,
    Edl,
    Brom,
    Preloader,
    Dfu,
    Recovery,
    Mtp,
    Diagnostic,
    Unknown,
}

impl fmt::Display for ServiceMode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Adb => "adb",
            Self::Fastboot => "fastboot",
            Self::Download => "download",
            Self::Edl => "edl",
            Self::Brom => "brom",
            Self::Preloader => "preloader",
            Self::Dfu => "dfu",
            Self::Recovery => "recovery",
            Self::Mtp => "mtp",
            Self::Diagnostic => "diagnostic",
            Self::Unknown => "unknown",
        })
    }
}

/// SoC family, when known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chipset {
    #[serde(rename = "mediatek")]
    MediaTek,
    Qualcomm,
    Exynos,
    Tensor,
    Kirin,
    Apple,
    Unisoc,
    Rockchip,
    Other,
}

impl fmt::Display for Chipset {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::MediaTek => "MediaTek",
            Self::Qualcomm => "Qualcomm",
            Self::Exynos => "Exynos",
            Self::Tensor => "Tensor",
            Self::Kirin => "Kirin",
            Self::Apple => "Apple",
            Self::Unisoc => "Unisoc",
            Self::Rockchip => "Rockchip",
            Self::Other => "other",
        })
    }
}

/// Device platform.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Android,
    Apple,
    Other,
}

impl fmt::Display for Platform {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Android => "Android",
            Self::Apple => "Apple",
            Self::Other => "other",
        })
    }
}

/// Snapshot of a USB device and its active configuration.
#[derive(Debug, Clone, Serialize)]
pub struct DeviceDescriptor {
    pub bus_id: String,
    pub address: u8,
    pub port_chain: Vec<u8>,
    pub vendor_id: u16,
    pub product_id: u16,
    pub class_code: u8,
    pub subclass_code: u8,
    pub protocol_code: u8,
    pub manufacturer: Option<String>,
    pub product: Option<String>,
    pub serial_number: Option<String>,
    pub speed: Option<String>,
    pub interfaces: Vec<InterfaceDescriptor>,
}

impl DeviceDescriptor {
    #[must_use]
    pub fn usb_id(&self) -> UsbId {
        UsbId::new(self.vendor_id, self.product_id)
    }

    /// Returns true when an interface matches. A `None` field acts as a wildcard.
    #[must_use]
    pub fn has_interface(&self, class: u8, subclass: Option<u8>, protocol: Option<u8>) -> bool {
        self.interfaces.iter().any(|interface| {
            interface.class_code == class
                && subclass.is_none_or(|value| interface.subclass_code == value)
                && protocol.is_none_or(|value| interface.protocol_code == value)
        })
    }

    #[must_use]
    pub fn is_adb(&self) -> bool {
        self.has_interface(0xff, Some(0x42), Some(0x01))
    }

    #[must_use]
    pub fn is_fastboot(&self) -> bool {
        self.has_interface(0xff, Some(0x42), Some(0x03))
    }

    /// Standard USB Still Image / PTP interface used by Android MTP mode.
    #[must_use]
    pub fn is_mtp(&self) -> bool {
        self.has_interface(0x06, Some(0x01), Some(0x01))
    }

    /// Compact location for tables. Uses the physical port chain when the OS
    /// provides one, which avoids exposing long Windows instance paths.
    #[must_use]
    pub fn location(&self) -> String {
        format_location(&self.bus_id, &self.port_chain, self.address)
    }

    /// Best-effort display name.
    #[must_use]
    pub fn label(&self) -> String {
        self.product
            .clone()
            .or_else(|| self.manufacturer.clone())
            .unwrap_or_else(|| "USB device".to_string())
    }

    #[must_use]
    pub fn interface_modes(&self) -> Vec<ServiceMode> {
        let mut modes = Vec::new();
        if self.is_adb() {
            modes.push(ServiceMode::Adb);
        }
        if self.is_fastboot() {
            modes.push(ServiceMode::Fastboot);
        }
        if self.is_mtp() {
            modes.push(ServiceMode::Mtp);
        }
        modes
    }
}

/// Formats a compact USB location from the bus identifier, port chain, and
/// device address.
#[must_use]
pub fn format_location(bus_id: &str, port_chain: &[u8], address: u8) -> String {
    let bus = if port_chain.is_empty() {
        if bus_id.chars().count() <= 12 {
            bus_id.to_string()
        } else {
            let tail: String = bus_id
                .chars()
                .rev()
                .take(8)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            format!("…{tail}")
        }
    } else {
        port_chain
            .iter()
            .map(u8::to_string)
            .collect::<Vec<_>>()
            .join(".")
    };
    format!("{bus}:{address:03}")
}

#[derive(Debug, Clone, Serialize)]
pub struct InterfaceDescriptor {
    pub number: u8,
    pub class_code: u8,
    pub subclass_code: u8,
    pub protocol_code: u8,
    pub endpoints: Vec<EndpointDescriptor>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndpointDirection {
    In,
    Out,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EndpointTransferType {
    Control,
    Isochronous,
    Bulk,
    Interrupt,
}

#[derive(Debug, Clone, Serialize)]
pub struct EndpointDescriptor {
    pub address: u8,
    pub direction: EndpointDirection,
    pub transfer_type: EndpointTransferType,
    pub max_packet_size: usize,
    pub interval: u8,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn descriptor(interfaces: Vec<InterfaceDescriptor>) -> DeviceDescriptor {
        DeviceDescriptor {
            bus_id: "1".into(),
            address: 2,
            port_chain: vec![1],
            vendor_id: 0x1234,
            product_id: 0x5678,
            class_code: 0,
            subclass_code: 0,
            protocol_code: 0,
            manufacturer: None,
            product: None,
            serial_number: None,
            speed: None,
            interfaces,
        }
    }

    fn interface(class: u8, subclass: u8, protocol: u8) -> InterfaceDescriptor {
        InterfaceDescriptor {
            number: 0,
            class_code: class,
            subclass_code: subclass,
            protocol_code: protocol,
            endpoints: Vec::new(),
        }
    }

    #[test]
    fn parses_and_formats_usb_ids() {
        let id: UsbId = "18d1:4ee0".parse().unwrap();
        assert_eq!(id, UsbId::new(0x18d1, 0x4ee0));
        assert_eq!(id.to_string(), "18d1:4ee0");
        assert!("18d1".parse::<UsbId>().is_err());
    }

    #[test]
    fn builds_compact_locations() {
        let mut device = descriptor(Vec::new());
        device.port_chain = vec![1, 4];
        device.address = 7;
        assert_eq!(device.location(), "1.4:007");

        device.port_chain.clear();
        device.bus_id = "PCIROOT(0)#PCI(1400)#USBROOT(0)".into();
        device.address = 4;
        assert!(device.location().starts_with('…'));
        assert!(device.location().ends_with(":004"));
    }

    #[test]
    fn detects_android_interfaces() {
        let adb = descriptor(vec![interface(0xff, 0x42, 0x01)]);
        assert!(adb.is_adb());
        assert!(!adb.is_fastboot());

        let fastboot = descriptor(vec![interface(0xff, 0x42, 0x03)]);
        assert!(fastboot.is_fastboot());
        assert_eq!(fastboot.interface_modes(), vec![ServiceMode::Fastboot]);

        let mtp = descriptor(vec![interface(0x06, 0x01, 0x01)]);
        assert!(mtp.is_mtp());
        assert_eq!(mtp.interface_modes(), vec![ServiceMode::Mtp]);

        assert!(descriptor(vec![interface(0xff, 0x00, 0x00)])
            .interface_modes()
            .is_empty());
    }
}
