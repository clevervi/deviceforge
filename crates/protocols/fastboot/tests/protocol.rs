use deviceforge_core::{Error, NullReporter};
use deviceforge_fastboot::Fastboot;
use deviceforge_testing::{MockTransport, ReadStep};

#[test]
fn flash_streams_image_and_sends_flash_command() {
    let transport = MockTransport::from_responses(&[b"DATA00000004", b"OKAY", b"OKAY"]);
    let mut fastboot = Fastboot::new(transport);

    fastboot
        .flash_bytes("boot", &[0xde, 0xad, 0xbe, 0xef], &NullReporter)
        .unwrap();

    let written = fastboot.transport_mut().written();
    assert!(written.starts_with(b"download:00000004"));
    assert!(written.ends_with(b"flash:boot"));
    assert!(written
        .windows(4)
        .any(|window| window == [0xde, 0xad, 0xbe, 0xef]));
}

#[test]
fn erase_failure_is_explicit() {
    let transport = MockTransport::from_responses(&[b"FAILpartition not found"]);
    let mut fastboot = Fastboot::new(transport);
    let error = fastboot.erase("cache", &NullReporter).unwrap_err();
    assert!(error.to_string().contains("partition not found"));
}

#[test]
fn disconnect_during_response_is_an_error() {
    let transport = MockTransport::new(vec![ReadStep::Closed]);
    let mut fastboot = Fastboot::new(transport);
    let error = fastboot.getvar("product", &NullReporter).unwrap_err();
    assert!(error.to_string().contains("closed"));
}

#[test]
fn timeout_during_download_is_an_error() {
    let transport = MockTransport::new(vec![
        ReadStep::Data(b"DATA00000004".to_vec()),
        ReadStep::Timeout,
    ]);
    let mut fastboot = Fastboot::new(transport);
    let error = fastboot
        .download_bytes(&[1, 2, 3, 4], &NullReporter)
        .unwrap_err();
    assert!(matches!(error, Error::Timeout(_)));
}

#[test]
fn reboot_maps_bootloader_target() {
    let transport = MockTransport::from_responses(&[b"OKAY"]);
    let mut fastboot = Fastboot::new(transport);
    fastboot.reboot(Some("bootloader"), &NullReporter).unwrap();
    assert_eq!(fastboot.transport_mut().written(), b"reboot-bootloader");
}

#[test]
fn oem_requires_argument() {
    let mut fastboot = Fastboot::new(MockTransport::default());
    assert!(fastboot.oem(&[], &NullReporter).is_err());
}
