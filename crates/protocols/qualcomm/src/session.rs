use std::time::Duration;

use deviceforge_core::Result;
use deviceforge_transports::{
    open_interface, InterfaceSelector, UsbBulkTransport, UsbSelector, UsbSessionInfo,
};

use crate::{negotiate, SaharaNegotiation, DEFAULT_TIMEOUT, EDL_PRODUCT, QUALCOMM_VENDOR};

/// Open Qualcomm EDL session.
pub struct SaharaDevice {
    transport: UsbBulkTransport,
    info: UsbSessionInfo,
}

impl SaharaDevice {
    pub fn open(serial: Option<&str>) -> Result<Self> {
        Self::open_with_timeout(serial, DEFAULT_TIMEOUT)
    }

    pub fn open_with_timeout(serial: Option<&str>, timeout: Duration) -> Result<Self> {
        let session = open_interface(
            UsbSelector::vendor(QUALCOMM_VENDOR, Some(EDL_PRODUCT), serial),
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

    pub fn negotiate(&mut self) -> Result<SaharaNegotiation> {
        negotiate(&mut self.transport)
    }

    #[must_use]
    pub fn info(&self) -> &UsbSessionInfo {
        &self.info
    }

    /// Escape hatch for a future Firehose layer. It does not expose Firehose
    /// by itself.
    pub fn transport_mut(&mut self) -> &mut UsbBulkTransport {
        &mut self.transport
    }
}
