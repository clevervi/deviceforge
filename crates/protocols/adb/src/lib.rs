//! ADB integration through the official local ADB server.
//!
//! DeviceForge deliberately does not reimplement ADB's RSA authentication.
//! The local server owns keys, pairing state, and authorization, while this
//! crate provides a typed and tested client for `host:`, `shell:`, `sync:`,
//! and `reboot:` services.

mod client;
mod protocol;
mod sync;

pub use client::{parse_devices, AdbClient, AdbDevice, ShellOutput};
pub use protocol::{AdbProtocol, METADATA};
