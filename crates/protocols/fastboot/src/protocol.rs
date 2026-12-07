use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::Fastboot,
    name: "Fastboot",
    description: "Host-driven fastboot protocol over USB bulk endpoints.",
    support: SupportLevel::Implemented,
    validation: ValidationStatus::Simulated,
    capabilities: &[
        Capability::Detect,
        Capability::Identify,
        Capability::Flash,
        Capability::Erase,
        Capability::Reboot,
    ],
    limitations: &[
        "Vendor-specific extensions are not assumed to exist.",
        "Physical hardware validation is pending.",
        "Windows requires the fastboot interface to be bound to WinUSB.",
    ],
};

/// Detects the standard Android fastboot interface.
#[derive(Debug, Default, Clone, Copy)]
pub struct FastbootProtocol;

impl ProtocolDriver for FastbootProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        device.is_fastboot().then(|| ProbeMatch {
            protocol: ProtocolId::Fastboot,
            mode: ServiceMode::Fastboot,
            confidence: 95,
            evidence: "USB interface ff/42/03".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::fastboot_device;

    #[test]
    fn probes_standard_fastboot_interface() {
        let found = FastbootProtocol
            .probe(&fastboot_device(0x18d1, 0x4ee0))
            .expect("must detect");
        assert_eq!(found.protocol, ProtocolId::Fastboot);
        assert_eq!(found.mode, ServiceMode::Fastboot);
    }

    #[test]
    fn does_not_probe_random_device() {
        let device = deviceforge_testing::device(0x1234, 0x5678, Vec::new());
        assert!(FastbootProtocol.probe(&device).is_none());
    }
}
