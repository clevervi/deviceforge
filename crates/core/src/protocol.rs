use std::fmt;

use serde::Serialize;

use crate::device::{DeviceDescriptor, ServiceMode};

/// Stable identifier for a supported protocol family.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProtocolId {
    Adb,
    Fastboot,
    #[serde(rename = "mtk-brom")]
    MtkBrom,
    #[serde(rename = "qualcomm-edl")]
    QualcommEdl,
    #[serde(rename = "samsung-odin")]
    SamsungOdin,
    #[serde(rename = "apple-recovery")]
    AppleRecovery,
}

impl ProtocolId {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Adb => "adb",
            Self::Fastboot => "fastboot",
            Self::MtkBrom => "mtk-brom",
            Self::QualcommEdl => "qualcomm-edl",
            Self::SamsungOdin => "samsung-odin",
            Self::AppleRecovery => "apple-recovery",
        }
    }
}

impl fmt::Display for ProtocolId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Operations a protocol can actually perform in this release.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    Detect,
    Identify,
    Shell,
    FileTransfer,
    Flash,
    Erase,
    Reboot,
    Handshake,
    Negotiate,
}

impl Capability {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Detect => "detect",
            Self::Identify => "identify",
            Self::Shell => "shell",
            Self::FileTransfer => "file transfer",
            Self::Flash => "flash",
            Self::Erase => "erase",
            Self::Reboot => "reboot",
            Self::Handshake => "handshake",
            Self::Negotiate => "negotiate",
        }
    }
}

/// How much of a protocol is implemented.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SupportLevel {
    /// Detection and read-only identification are implemented.
    DetectionOnly,
    /// A limited, explicitly bounded protocol exchange is implemented.
    Experimental,
    /// A production protocol path is implemented.
    Implemented,
}

impl fmt::Display for SupportLevel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::DetectionOnly => "detection-only",
            Self::Experimental => "experimental",
            Self::Implemented => "implemented",
        })
    }
}

/// Validation level used by the public validation matrix.
///
/// `Implemented` means the behavior is covered by automated tests that do not
/// need a physical device. `Simulated` means the protocol was exercised against
/// a simulated transport or server only. `HardwarePending` means no physical
/// device validation has been recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationStatus {
    Implemented,
    Simulated,
    HardwarePending,
}

impl fmt::Display for ValidationStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Implemented => "IMPLEMENTED",
            Self::Simulated => "SIMULATED",
            Self::HardwarePending => "HARDWARE_PENDING",
        })
    }
}

/// Static, auditable description of a protocol implementation.
#[derive(Debug, Clone, Copy)]
pub struct ProtocolMetadata {
    pub id: ProtocolId,
    pub name: &'static str,
    pub description: &'static str,
    pub support: SupportLevel,
    pub validation: ValidationStatus,
    pub capabilities: &'static [Capability],
    pub limitations: &'static [&'static str],
}

/// Result of matching a descriptor against a protocol driver.
#[derive(Debug, Clone, Serialize)]
pub struct ProbeMatch {
    pub protocol: ProtocolId,
    pub mode: ServiceMode,
    pub confidence: u8,
    pub evidence: String,
}

/// Contract implemented by every protocol detector.
///
/// `probe` must inspect descriptors only and must not open or write to a
/// device. Protocol sessions are implemented by each protocol crate behind a
/// concrete API.
pub trait ProtocolDriver: Send + Sync {
    fn metadata(&self) -> &'static ProtocolMetadata;
    fn probe(&self, device: &DeviceDescriptor) -> Option<ProbeMatch>;
}

/// Registry of compiled protocol drivers.
#[derive(Default)]
pub struct ProtocolRegistry {
    drivers: Vec<Box<dyn ProtocolDriver>>,
}

impl ProtocolRegistry {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, driver: Box<dyn ProtocolDriver>) {
        self.drivers.push(driver);
    }

    pub fn metadata(&self) -> impl Iterator<Item = &'static ProtocolMetadata> + '_ {
        self.drivers.iter().map(|driver| driver.metadata())
    }

    /// Returns all protocol matches, highest confidence first.
    #[must_use]
    pub fn probe_all(&self, device: &DeviceDescriptor) -> Vec<ProbeMatch> {
        let mut matches: Vec<ProbeMatch> = self
            .drivers
            .iter()
            .filter_map(|driver| driver.probe(device))
            .collect();
        matches.sort_by(|left, right| {
            right
                .confidence
                .cmp(&left.confidence)
                .then_with(|| left.protocol.as_str().cmp(right.protocol.as_str()))
        });
        matches
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.drivers.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_labels_match_the_public_matrix() {
        assert_eq!(ValidationStatus::Implemented.to_string(), "IMPLEMENTED");
        assert_eq!(ValidationStatus::Simulated.to_string(), "SIMULATED");
        assert_eq!(
            ValidationStatus::HardwarePending.to_string(),
            "HARDWARE_PENDING"
        );
    }

    #[test]
    fn protocol_ids_are_stable() {
        assert_eq!(ProtocolId::Adb.as_str(), "adb");
        assert_eq!(ProtocolId::MtkBrom.as_str(), "mtk-brom");
        assert_eq!(ProtocolId::QualcommEdl.as_str(), "qualcomm-edl");
    }

    #[test]
    fn protocol_ids_serialize_like_their_stable_names() {
        for id in [
            ProtocolId::Adb,
            ProtocolId::Fastboot,
            ProtocolId::MtkBrom,
            ProtocolId::QualcommEdl,
            ProtocolId::SamsungOdin,
            ProtocolId::AppleRecovery,
        ] {
            assert_eq!(
                serde_json::to_value(id).unwrap(),
                serde_json::Value::String(id.as_str().into())
            );
        }
    }
}
