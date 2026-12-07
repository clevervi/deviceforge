use std::time::Duration;

use deviceforge_core::Result;
use deviceforge_transports::{
    open_interface, scan, InterfaceSelector, UsbBulkTransport, UsbSelector, UsbSessionInfo,
};
use serde::Serialize;

use super::proto::Fastboot;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Serialize)]
pub struct FastbootInfo {
    pub bus_id: String,
    pub address: u8,
    pub location: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub serial: Option<String>,
    pub product: Option<String>,
}

impl FastbootInfo {
    #[must_use]
    pub fn usb_id(&self) -> String {
        format!("{:04x}:{:04x}", self.vendor_id, self.product_id)
    }
}

/// Lists USB devices exposing the standard fastboot interface.
pub fn list() -> Result<Vec<FastbootInfo>> {
    Ok(scan()?
        .into_iter()
        .filter(|device| device.is_fastboot())
        .map(|device| FastbootInfo {
            bus_id: device.bus_id.clone(),
            address: device.address,
            location: device.location(),
            vendor_id: device.vendor_id,
            product_id: device.product_id,
            serial: device.serial_number,
            product: device.product,
        })
        .collect())
}

/// An open fastboot session over USB.
pub struct FastbootDevice {
    fastboot: Fastboot<UsbBulkTransport>,
    info: UsbSessionInfo,
}

impl FastbootDevice {
    pub fn open(serial: Option<&str>) -> Result<Self> {
        Self::open_with_timeout(serial, DEFAULT_TIMEOUT)
    }

    pub fn open_with_timeout(serial: Option<&str>, timeout: Duration) -> Result<Self> {
        let session = open_interface(UsbSelector::any(serial), InterfaceSelector::fastboot())?;
        let mut transport = session.transport;
        transport.set_timeout(timeout);
        transport.clear_halt_best_effort();

        Ok(Self {
            fastboot: Fastboot::new(transport),
            info: session.info,
        })
    }

    #[must_use]
    pub fn info(&self) -> &UsbSessionInfo {
        &self.info
    }

    pub fn fastboot(&mut self) -> &mut Fastboot<UsbBulkTransport> {
        &mut self.fastboot
    }
}
