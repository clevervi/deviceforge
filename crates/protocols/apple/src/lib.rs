//! Apple DFU / Recovery.
//!
//! Scope: detection and mode identification only. Restore, firmware upload,
//! and activation flows are not implemented and are out of scope for this
//! release. DeviceForge does not bypass Activation Lock or any security check.

use deviceforge_core::{
    Capability, DeviceDescriptor, ProbeMatch, ProtocolDriver, ProtocolId, ProtocolMetadata,
    ServiceMode, SupportLevel, ValidationStatus,
};

pub static METADATA: ProtocolMetadata = ProtocolMetadata {
    id: ProtocolId::AppleRecovery,
    name: "Apple DFU / Recovery",
    description: "Detection of Apple DFU and recovery-mode USB interfaces.",
    support: SupportLevel::DetectionOnly,
    validation: ValidationStatus::Simulated,
    capabilities: &[Capability::Detect, Capability::Identify],
    limitations: &[
        "Restore and firmware upload are not implemented.",
        "libimobiledevice/idevicerestore are not linked.",
        "Activation Lock and security bypasses are expressly out of scope.",
        "Physical hardware validation is pending.",
    ],
};

#[derive(Debug, Default, Clone, Copy)]
pub struct AppleRecoveryProtocol;

impl ProtocolDriver for AppleRecoveryProtocol {
    fn metadata(&self) -> &'static ProtocolMetadata {
        &METADATA
    }

    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch> {
        let mode = match (device.vendor_id, device.product_id) {
            (0x05ac, 0x1227) => ServiceMode::Dfu,
            (0x05ac, 0x1281) => ServiceMode::Recovery,
            _ => return None,
        };

        Some(ProbeMatch {
            protocol: ProtocolId::AppleRecovery,
            mode,
            confidence: 99,
            evidence: format!(
                "Apple USB id {:04x}:{:04x}",
                device.vendor_id, device.product_id
            ),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::device;

    #[test]
    fn detects_dfu_and_recovery() {
        assert_eq!(
            AppleRecoveryProtocol
                .probe(&device(0x05ac, 0x1227, Vec::new()))
                .unwrap()
                .mode,
            ServiceMode::Dfu
        );
        assert_eq!(
            AppleRecoveryProtocol
                .probe(&device(0x05ac, 0x1281, Vec::new()))
                .unwrap()
                .mode,
            ServiceMode::Recovery
        );
    }

    #[test]
    fn does_not_claim_normal_idevice() {
        assert!(AppleRecoveryProtocol
            .probe(&device(0x05ac, 0x12a8, Vec::new()))
            .is_none());
    }
}
