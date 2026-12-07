use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::QualcommEdl,
    name: "Qualcomm EDL / Sahara",
    description: "Qualcomm Emergency Download detection and Sahara negotiation.",
    support: SupportLevel::Experimental,
    validation: ValidationStatus::Simulated,
    capabilities: &[
        Capability::Detect,
        Capability::Identify,
        Capability::Negotiate,
    ],
    limitations: &[
        "Firehose programming is not implemented.",
        "No firmware image is uploaded.",
        "No partition is read or written.",
        "Physical hardware validation is pending.",
    ],
};

#[derive(Debug, Default, Clone, Copy)]
pub struct QualcommEdlProtocol;

impl ProtocolDriver for QualcommEdlProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        if (device.vendor_id, device.product_id) == (0x05c6, 0x9008) {
            Some(ProbeMatch {
                protocol: ProtocolId::QualcommEdl,
                mode: ServiceMode::Edl,
                confidence: 99,
                evidence: "Qualcomm EDL USB id 05c6:9008".into(),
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
    fn detects_edl_9008() {
        let found = QualcommEdlProtocol
            .probe(&device(0x05c6, 0x9008, Vec::new()))
            .unwrap();
        assert_eq!(found.mode, ServiceMode::Edl);
    }
}
