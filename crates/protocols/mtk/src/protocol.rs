use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::MtkBrom,
    name: "MediaTek BROM",
    description: "MediaTek BootROM detection and initial handshake.",
    support: SupportLevel::Experimental,
    validation: ValidationStatus::Simulated,
    capabilities: &[
        Capability::Detect,
        Capability::Identify,
        Capability::Handshake,
    ],
    limitations: &[
        "Download Agent upload is not implemented.",
        "Preloader protocol is not implemented.",
        "No partition read or write is exposed.",
        "Physical hardware validation is pending.",
    ],
};

#[derive(Debug, Default, Clone, Copy)]
pub struct MtkBromProtocol;

impl ProtocolDriver for MtkBromProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        match (device.vendor_id, device.product_id) {
            (0x0e8d, 0x0003) => Some(ProbeMatch {
                protocol: ProtocolId::MtkBrom,
                mode: ServiceMode::Brom,
                confidence: 99,
                evidence: "MediaTek BootROM USB id 0e8d:0003".into(),
            }),
            (0x0e8d, 0x2000 | 0x201c) => Some(ProbeMatch {
                protocol: ProtocolId::MtkBrom,
                mode: ServiceMode::Preloader,
                confidence: 95,
                evidence: "MediaTek preloader USB id".into(),
            }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::device;

    #[test]
    fn detects_brom_and_preloader() {
        let brom = MtkBromProtocol
            .probe(&device(0x0e8d, 0x0003, Vec::new()))
            .unwrap();
        assert_eq!(brom.mode, ServiceMode::Brom);

        let preloader = MtkBromProtocol
            .probe(&device(0x0e8d, 0x2000, Vec::new()))
            .unwrap();
        assert_eq!(preloader.mode, ServiceMode::Preloader);
    }
}
