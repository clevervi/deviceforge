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
    }
}
