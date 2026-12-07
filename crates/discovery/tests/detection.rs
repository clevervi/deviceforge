use deviceforge_core::{ProtocolId, ServiceMode};
use deviceforge_discovery::{default_registry, discover, DeviceDatabase, Severity};
use deviceforge_testing::{adb_device, device, fastboot_device};

#[test]
fn known_device_gets_profile_and_protocol() {
    let database = DeviceDatabase::builtin().unwrap();
    let registry = default_registry();
    let discovered = discover(&database, &registry, vec![fastboot_device(0x18d1, 0x4ee0)]);

    let device = &discovered[0];
    assert_eq!(device.profile.as_ref().unwrap().profile_id, "google-pixel");
    assert!(device
        .protocols
        .iter()
        .any(|protocol| protocol.protocol == ProtocolId::Fastboot));
    assert_eq!(device.modes, vec![ServiceMode::Fastboot]);
}

#[test]
fn unknown_android_uses_generic_fallback() {
    let database = DeviceDatabase::builtin().unwrap();
    let registry = default_registry();
    let discovered = discover(&database, &registry, vec![adb_device(0x9999, 0x0001)]);

    let device = &discovered[0];
    assert_eq!(device.profile.as_ref().unwrap().profile_id, "generic-adb");
    assert!(device
        .protocols
        .iter()
        .any(|protocol| protocol.protocol == ProtocolId::Adb));
}

#[test]
fn detects_samsung_download_and_apple_dfu() {
    let database = DeviceDatabase::builtin().unwrap();
    let registry = default_registry();
    let discovered = discover(
        &database,
        &registry,
        vec![
            device(0x04e8, 0x685d, Vec::new()),
            device(0x05ac, 0x1227, Vec::new()),
        ],
    );

    assert_eq!(discovered[0].protocols[0].protocol, ProtocolId::SamsungOdin);
    assert_eq!(
        discovered[1].protocols[0].protocol,
        ProtocolId::AppleRecovery
    );
    assert_eq!(discovered[1].protocols[0].mode, ServiceMode::Dfu);
}

#[test]
fn overlay_adds_a_device_without_recompiling() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(
        directory.path().join("custom.toml"),
        r#"
schema_version = 1

[[vendors]]
id = "custom"
name = "Custom Vendor"

[[vendors.devices]]
id = "custom-adb"
name = "Custom ADB Device"
platform = "android"

[[vendors.devices.usb]]
vendor = "0x9999"
product = "0x0001"
modes = ["adb"]
confidence = 88
"#,
    )
    .unwrap();

    let database = DeviceDatabase::load_with_overlay(Some(directory.path())).unwrap();
    let found = database
        .match_device(&adb_device(0x9999, 0x0001))
        .expect("overlay must match");
    assert_eq!(found.profile_id, "custom-adb");
    assert_eq!(found.confidence, 88);
    assert!(database
        .validate()
        .iter()
        .all(|issue| issue.severity != Severity::Error));
}

#[test]
fn malformed_overlay_is_rejected() {
    let directory = tempfile::tempdir().unwrap();
    std::fs::write(directory.path().join("broken.toml"), "not = [valid").unwrap();
    assert!(DeviceDatabase::load_with_overlay(Some(directory.path())).is_err());
}
