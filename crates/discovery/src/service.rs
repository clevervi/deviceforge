use std::collections::HashSet;

use deviceforge_core::{DeviceDescriptor, ProbeMatch, ProtocolRegistry, Result, ServiceMode};
use serde::Serialize;

use crate::db::{DeviceDatabase, DeviceMatch};

#[derive(Debug, Clone, Serialize)]
pub struct DiscoveredDevice {
    pub usb: DeviceDescriptor,
    pub profile: Option<DeviceMatch>,
    pub protocols: Vec<ProbeMatch>,
    pub modes: Vec<ServiceMode>,
}

impl DiscoveredDevice {
    /// Whether this device is relevant to DeviceForge.
    ///
    /// Host hardware such as webcams, card readers, hubs, and Bluetooth
    /// adapters matches neither the mobile device database nor a compiled
    /// protocol and is excluded from the product UI and the CLI listing.
    #[must_use]
    pub fn is_relevant(&self) -> bool {
        self.profile.is_some() || !self.protocols.is_empty()
    }
}

/// Combines USB descriptors, the device database, and protocol probes.
pub struct DiscoveryService<'a> {
    database: &'a DeviceDatabase,
    registry: &'a ProtocolRegistry,
}

impl<'a> DiscoveryService<'a> {
    #[must_use]
    pub fn new(database: &'a DeviceDatabase, registry: &'a ProtocolRegistry) -> Self {
        Self { database, registry }
    }

    pub fn scan(&self) -> Result<Vec<DiscoveredDevice>> {
        let devices = deviceforge_transports::scan()?;
        Ok(discover(self.database, self.registry, devices))
    }

    /// Scans USB and keeps only devices relevant to DeviceForge.
    pub fn scan_relevant(&self) -> Result<Vec<DiscoveredDevice>> {
        Ok(self
            .scan()?
            .into_iter()
            .filter(DiscoveredDevice::is_relevant)
            .collect())
    }
}

/// Pure discovery pipeline used by the CLI and integration tests.
#[must_use]
pub fn discover(
    database: &DeviceDatabase,
    registry: &ProtocolRegistry,
    devices: Vec<DeviceDescriptor>,
) -> Vec<DiscoveredDevice> {
    devices
        .into_iter()
        .map(|usb| {
            let profile = database
                .match_device(&usb)
                .or_else(|| database.mtp_candidate(&usb))
                .or_else(|| DeviceDatabase::generic_match(&usb));
            let protocols = registry.probe_all(&usb);
            let modes = merge_modes(&usb, profile.as_ref(), &protocols);

            DiscoveredDevice {
                usb,
                profile,
                protocols,
                modes,
            }
        })
        .collect()
}

fn merge_modes(
    device: &DeviceDescriptor,
    profile: Option<&DeviceMatch>,
    protocols: &[ProbeMatch],
) -> Vec<ServiceMode> {
    let mut modes = device.interface_modes();
    if let Some(profile) = profile {
        modes.extend(profile.modes.iter().copied());
    }
    modes.extend(protocols.iter().map(|protocol| protocol.mode));

    let mut seen = HashSet::new();
    modes.retain(|mode| seen.insert(*mode));
    modes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::default_registry;
    use deviceforge_testing::fastboot_device;

    #[test]
    fn combines_profile_and_protocol_matches() {
        let database = DeviceDatabase::builtin().unwrap();
        let registry = default_registry();
        let devices = discover(&database, &registry, vec![fastboot_device(0x18d1, 0x4ee0)]);

        assert_eq!(devices.len(), 1);
        let device = &devices[0];
        assert_eq!(device.profile.as_ref().unwrap().profile_id, "google-pixel");
        assert!(device
            .protocols
            .iter()
            .any(|protocol| protocol.protocol == deviceforge_core::ProtocolId::Fastboot));
        assert!(device.modes.contains(&ServiceMode::Fastboot));
    }

    #[test]
    fn unknown_android_gets_generic_profile() {
        let database = DeviceDatabase::builtin().unwrap();
        let registry = default_registry();
        let devices = discover(&database, &registry, vec![fastboot_device(0x9999, 0x0001)]);
        assert_eq!(
            devices[0].profile.as_ref().unwrap().profile_id,
            "generic-fastboot"
        );
        assert!(devices[0].is_relevant());
    }

    #[test]
    fn host_hardware_without_profile_or_protocol_is_not_relevant() {
        use deviceforge_testing::interface;

        let database = DeviceDatabase::builtin().unwrap();
        let registry = default_registry();
        let webcam = deviceforge_testing::device(0x13d3, 0x56e6, vec![interface(0x0e, 0x01, 0x00)]);
        let devices = discover(&database, &registry, vec![webcam]);
        assert!(devices[0].profile.is_none());
        assert!(devices[0].protocols.is_empty());
        assert!(!devices[0].is_relevant());
    }
}
