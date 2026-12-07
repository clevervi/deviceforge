use std::time::Duration;

use deviceforge_core::Result;
use deviceforge_transports::{
    open_interface, InterfaceSelector, UsbBulkTransport, UsbSelector, UsbSessionInfo,
};

use crate::{negotiate, BromHandshake, BROM_PRODUCT, BROM_VENDOR, DEFAULT_TIMEOUT};

/// Open MediaTek BootROM session.
pub struct BromDevice {
    transport: UsbBulkTransport,
    info: UsbSessionInfo,
}

impl BromDevice {
    pub fn open(serial: Option<&str>) -> Result<Self> {
        Self::open_with_timeout(serial, DEFAULT_TIMEOUT)
    }

    pub fn open_with_timeout(serial: Option<&str>, timeout: Duration) -> Result<Self> {
        let session = open_interface(
            UsbSelector::vendor(BROM_VENDOR, Some(BROM_PRODUCT), serial),
            InterfaceSelector::any(),
        )?;
        let mut transport = session.transport;
        transport.set_timeout(timeout);
        transport.clear_halt_best_effort();
        Ok(Self {
            transport,
            info: session.info,
        })
    }

    pub fn handshake(&mut self) -> Result<BromHandshake> {
        negotiate(&mut self.transport)
    }

    #[must_use]
    pub fn info(&self) -> &UsbSessionInfo {
        &self.info
    }

    /// Escape hatch for a future Download Agent layer. It does not expose any
    /// operation by itself.
    pub fn transport_mut(&mut self) -> &mut UsbBulkTransport {
        &mut self.transport
    }
}
