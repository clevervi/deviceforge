use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::Adb,
    name: "Android Debug Bridge",
    description: "Client for the official local ADB server.",
    support: SupportLevel::Implemented,
    validation: ValidationStatus::Simulated,
    capabilities: &[
        Capability::Detect,
        Capability::Identify,
        Capability::Shell,
        Capability::FileTransfer,
        Capability::Reboot,
    ],
    limitations: &[
        "Requires the local adb server and a device authorized by the user.",
        "Native USB ADB authentication is intentionally not reimplemented.",
        "Physical hardware validation is pending.",
    ],
};

#[derive(Debug, Default, Clone, Copy)]
pub struct AdbProtocol;

impl ProtocolDriver for AdbProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        device.is_adb().then(|| ProbeMatch {
            protocol: ProtocolId::Adb,
            mode: ServiceMode::Adb,
            confidence: 90,
            evidence: "USB interface ff/42/01".into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::adb_device;

    #[test]
    fn detects_adb_interface() {
        let found = AdbProtocol.probe(&adb_device(0x18d1, 0x4ee7)).unwrap();
        assert_eq!(found.mode, ServiceMode::Adb);
    }
}
