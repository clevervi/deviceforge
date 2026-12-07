//! Test infrastructure shared by protocol and integration tests.
//!
//! This crate is intentionally `publish = false`: it is compiled only in the
//! workspace and is not part of the public API of released crates.

pub mod adb;
pub mod fixtures;
pub mod mock;
pub mod server;

pub use fixtures::{adb_device, device, fastboot_device, interface};
pub use mock::{MockTransport, ReadStep};
pub use server::ScriptedServer;
