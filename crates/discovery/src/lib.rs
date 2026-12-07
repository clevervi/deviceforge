//! Device discovery and the open device database.

pub mod db;
pub mod registry;
pub mod service;

pub use db::{DbStats, DeviceDatabase, DeviceMatch, Severity, ValidationIssue, Vendor};
pub use registry::default_registry;
pub use service::{discover, DiscoveredDevice, DiscoveryService};
