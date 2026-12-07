//! MediaTek BootROM (BROM).
//!
//! Scope: detection, identification, and the initial `0xa0 -> 0x5a` handshake.
//! Download Agent upload and partition access are intentionally not implemented
//! and must not be advertised as available.

mod protocol;
mod session;

use std::time::Duration;

use deviceforge_core::{ByteTransport, Error, Result, UsbId};
use serde::Serialize;

pub use protocol::{MtkBromProtocol, METADATA};
pub use session::BromDevice;

pub const BROM_VENDOR: u16 = 0x0e8d;
pub const BROM_PRODUCT: u16 = 0x0003;
pub const HANDSHAKE_COMMAND: u8 = 0xa0;
pub const HANDSHAKE_RESPONSE: u8 = 0x5a;
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Serialize)]
pub struct BromHandshake {
    pub response: u8,
}

/// Performs the BROM handshake on an already-open transport.
pub fn negotiate<T: ByteTransport>(transport: &mut T) -> Result<BromHandshake> {
    transport.write_all(&[HANDSHAKE_COMMAND])?;
    let mut response = [0u8; 1];
    transport.read_exact(&mut response)?;

    if response[0] != HANDSHAKE_RESPONSE {
        return Err(Error::Protocol(format!(
            "unexpected BROM handshake response 0x{:02x}; expected 0x{:02x}",
            response[0], HANDSHAKE_RESPONSE
        )));
    }

    Ok(BromHandshake {
        response: response[0],
    })
}

#[must_use]
pub fn brom_usb_id() -> UsbId {
    UsbId::new(BROM_VENDOR, BROM_PRODUCT)
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::{MockTransport, ReadStep};

    #[test]
    fn performs_documented_handshake() {
        let mut transport = MockTransport::new(vec![ReadStep::Data(vec![0x5a])]);
        let handshake = negotiate(&mut transport).expect("handshake");
        assert_eq!(handshake.response, 0x5a);
        assert_eq!(transport.written(), &[0xa0]);
    }

    #[test]
    fn rejects_wrong_response() {
        let mut transport = MockTransport::new(vec![ReadStep::Data(vec![0x00])]);
        let error = negotiate(&mut transport).unwrap_err();
        assert!(error.to_string().contains("unexpected BROM handshake"));
    }

    #[test]
    fn reports_timeout() {
        let mut transport = MockTransport::new(vec![ReadStep::Timeout]);
        let error = negotiate(&mut transport).unwrap_err();
        assert!(matches!(error, Error::Timeout(_)));
    }

    #[test]
    fn reports_closed_transport() {
        let mut transport = MockTransport::new(vec![ReadStep::Closed]);
        let error = negotiate(&mut transport).unwrap_err();
        assert!(error.to_string().contains("closed"));
    }
}
