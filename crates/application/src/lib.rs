//! Reusable application services.
//!
//! The desktop IPC layer uses this crate directly. It composes the same
//! discovery, diagnostics, security, and protocol crates the CLI uses, so the
//! GUI never reimplements a protocol and never shells out to `deviceforge.exe`.

mod dto;
mod service;

pub use dto::{
    DashboardData, DeviceDetails, DeviceSummary, MtkResult, ProtocolInfo, RawUsbDevice,
    SaharaResult, ToolStatus, VerifyResult,
};
pub use service::{find_adb, ApplicationService};
