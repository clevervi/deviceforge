use deviceforge_core::ProtocolRegistry;

use deviceforge_adb::AdbProtocol;
use deviceforge_apple::AppleRecoveryProtocol;
use deviceforge_fastboot::FastbootProtocol;
use deviceforge_mtk::MtkBromProtocol;
use deviceforge_qualcomm::QualcommEdlProtocol;
use deviceforge_samsung::SamsungOdinProtocol;

/// Registry of every protocol compiled into this build.
#[must_use]
pub fn default_registry() -> ProtocolRegistry {
    let mut registry = ProtocolRegistry::new();
    registry.register(Box::new(FastbootProtocol));
    registry.register(Box::new(AdbProtocol));
    registry.register(Box::new(MtkBromProtocol));
    registry.register(Box::new(QualcommEdlProtocol));
    registry.register(Box::new(SamsungOdinProtocol));
    registry.register(Box::new(AppleRecoveryProtocol));
    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registers_every_protocol_once() {
        let registry = default_registry();
        let ids: Vec<_> = registry.metadata().map(|metadata| metadata.id).collect();
        assert_eq!(ids.len(), 6);
        assert!(ids.contains(&deviceforge_core::ProtocolId::Adb));
        assert!(ids.contains(&deviceforge_core::ProtocolId::MtkBrom));
    }
}
