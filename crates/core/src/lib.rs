//! DeviceForge core contracts.
//!
//! This crate intentionally has no USB, network, or CLI dependencies. It
//! defines the vocabulary shared by transports, discovery, protocol drivers,
//! diagnostics, operations, and the command-line interface.

pub mod device;
pub mod error;
pub mod firmware;
pub mod progress;
pub mod protocol;
pub mod transport;

pub use device::{
    format_location, Chipset, DeviceDescriptor, EndpointDescriptor, EndpointDirection,
    EndpointTransferType, InterfaceDescriptor, Platform, ServiceMode, UsbId,
};
pub use error::{Error, Result};
pub use progress::{ConsoleReporter, LogLevel, NullReporter, Progress, Reporter};
pub use protocol::{
    Capability, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata, ProtocolRegistry,
    SupportLevel, ValidationStatus,
};
pub use transport::ByteTransport;

/// Formats a byte count using binary units.
#[must_use]
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }

    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }

    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

#[cfg(test)]
mod tests {
    use super::format_bytes;

    #[test]
    fn formats_binary_units() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(1024), "1.00 KiB");
        assert_eq!(format_bytes(1024 * 1024), "1.00 MiB");
        assert_eq!(format_bytes(4 * 1024 * 1024 * 1024), "4.00 GiB");
    }
}
