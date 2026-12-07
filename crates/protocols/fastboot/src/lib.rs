//! Native fastboot implementation.
//!
//! The wire protocol is generic over [`deviceforge_core::ByteTransport`] and
//! is tested with simulated transports. The USB session lives in [`usb`] and
//! is marked HARDWARE_PENDING until validated on physical devices.

mod proto;
mod protocol;
mod usb;

pub use proto::{validate_partition_name, Fastboot, Response, ResponseKind};
pub use protocol::{FastbootProtocol, METADATA};
pub use usb::{list, FastbootDevice, FastbootInfo};
