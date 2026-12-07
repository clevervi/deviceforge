//! Samsung Download / Odin.
//!
//! Scope: detection and identification only. The Odin wire protocol, PIT
//! parsing, and flashing are explicitly not implemented in this release.

use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::SamsungOdin,
    name: "Samsung Download / Odin",
    description: "Detection of Samsung Download mode interfaces.",
    support: SupportLevel::DetectionOnly,
    validation: ValidationStatus::Simulated,
    capabilities: &[Capability::Detect, Capability::Identify],
    limitations: &[
        "Odin framing and flashing are not implemented.",
        "PIT parsing is not implemented.",
        "No partition operation is exposed.",
        "Physical hardware validation is pending.",
    ],
};

#[derive(Debug, Default, Clone, Copy)]
pub struct SamsungOdinProtocol;

impl ProtocolDriver for SamsungOdinProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        if (device.vendor_id, device.product_id) == (0x04e8, 0x685d) {
            Some(ProbeMatch {
                protocol: ProtocolId::SamsungOdin,
                mode: ServiceMode::Download,
                confidence: 99,
                evidence: "Samsung Download mode USB id 04e8:685d".into(),
            })
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::device;

    #[test]
    fn detects_download_mode() {
        let found = SamsungOdinProtocol
            .probe(&device(0x04e8, 0x685d, Vec::new()))
            .unwrap();
        assert_eq!(found.mode, ServiceMode::Download);
        assert_eq!(METADATA.support, SupportLevel::DetectionOnly);
    }

    #[test]
    fn does_not_claim_normal_usb_mode() {
        assert!(SamsungOdinProtocol
            .probe(&device(0x04e8, 0x6860, Vec::new()))
            .is_none());
    }
}
