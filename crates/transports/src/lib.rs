//! Transport implementations.
//!
//! `nusb` is used instead of libusb/rusb: it is pure Rust, cross-platform, and
//! licensed MIT/Apache-2.0, which keeps DeviceForge's licensing simple and
//! removes a C toolchain dependency.

pub mod usb;

pub use usb::{
    open_interface, scan, InterfaceSelector, UsbBulkTransport, UsbSelector, UsbSession,
    UsbSessionInfo,
};
