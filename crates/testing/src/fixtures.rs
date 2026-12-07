use deviceforge_core::{
    DeviceDescriptor, EndpointDescriptor, EndpointDirection, EndpointTransferType,
    InterfaceDescriptor,
};

/// Builds a descriptor with a single interface and no endpoints.
#[must_use]
pub fn device(
    vendor_id: u16,
    product_id: u16,
    interfaces: Vec<InterfaceDescriptor>,
) -> DeviceDescriptor {
    DeviceDescriptor {
        bus_id: "1".into(),
        address: 2,
        port_chain: vec![1],
        vendor_id,
        product_id,
        class_code: 0,
        subclass_code: 0,
        protocol_code: 0,
        manufacturer: Some("DeviceForge Test".into()),
        product: Some("Test Device".into()),
        serial_number: Some("TEST123".into()),
        speed: Some("High".into()),
        interfaces,
    }
}

#[must_use]
pub fn interface(class: u8, subclass: u8, protocol: u8) -> InterfaceDescriptor {
    InterfaceDescriptor {
        number: 0,
        class_code: class,
        subclass_code: subclass,
        protocol_code: protocol,
        endpoints: vec![
            endpoint(0x81, EndpointDirection::In),
            endpoint(0x01, EndpointDirection::Out),
        ],
    }
}

#[must_use]
pub fn endpoint(address: u8, direction: EndpointDirection) -> EndpointDescriptor {
    EndpointDescriptor {
        address,
        direction,
        transfer_type: EndpointTransferType::Bulk,
        max_packet_size: 512,
        interval: 0,
    }
}

#[must_use]
pub fn fastboot_device(vendor_id: u16, product_id: u16) -> DeviceDescriptor {
    device(vendor_id, product_id, vec![interface(0xff, 0x42, 0x03)])
}

#[must_use]
pub fn adb_device(vendor_id: u16, product_id: u16) -> DeviceDescriptor {
    device(vendor_id, product_id, vec![interface(0xff, 0x42, 0x01)])
}
