use std::collections::VecDeque;
use std::time::Duration;

use deviceforge_core::{
    ByteTransport, DeviceDescriptor, EndpointDescriptor, EndpointDirection, EndpointTransferType,
    Error, InterfaceDescriptor, Result,
};
use nusb::descriptors::TransferType;
use nusb::transfer::{Buffer, Bulk, Direction, In, Out, TransferError};
use nusb::{DeviceInfo, MaybeFuture};
use serde::Serialize;

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);
const WRITE_CHUNK: usize = 1024 * 1024;

/// Scans all USB devices visible to the operating system.
///
/// Interfaces are filled from cached OS data where available. If the OS does
/// not expose interface summaries (notably some Windows composite devices),
/// DeviceForge makes a best-effort read-only open to read the active
/// configuration. It never claims an interface or transfers data here.
pub fn scan() -> Result<Vec<DeviceDescriptor>> {
    let devices = nusb::list_devices().wait().map_err(usb_error)?;
    let mut result: Vec<DeviceDescriptor> = devices.map(|info| describe(&info)).collect();
    result.sort_by(|left, right| {
        left.bus_id
            .cmp(&right.bus_id)
            .then_with(|| left.address.cmp(&right.address))
    });
    Ok(result)
}

fn describe(info: &DeviceInfo) -> DeviceDescriptor {
    let mut interfaces: Vec<InterfaceDescriptor> = info
        .interfaces()
        .map(|interface| InterfaceDescriptor {
            number: interface.interface_number(),
            class_code: interface.class(),
            subclass_code: interface.subclass(),
            protocol_code: interface.protocol(),
            endpoints: Vec::new(),
        })
        .collect();

    if interfaces.is_empty() {
        if let Ok(device) = info.open().wait() {
            if let Ok(configuration) = device.active_configuration() {
                interfaces = configuration
                    .interface_alt_settings()
                    .filter(|interface| interface.alternate_setting() == 0)
                    .map(|interface| InterfaceDescriptor {
                        number: interface.interface_number(),
                        class_code: interface.class(),
                        subclass_code: interface.subclass(),
                        protocol_code: interface.protocol(),
                        endpoints: interface
                            .endpoints()
                            .map(|endpoint| EndpointDescriptor {
                                address: endpoint.address(),
                                direction: match endpoint.direction() {
                                    Direction::In => EndpointDirection::In,
                                    Direction::Out => EndpointDirection::Out,
                                },
                                transfer_type: match endpoint.transfer_type() {
                                    TransferType::Control => EndpointTransferType::Control,
                                    TransferType::Isochronous => EndpointTransferType::Isochronous,
                                    TransferType::Bulk => EndpointTransferType::Bulk,
                                    TransferType::Interrupt => EndpointTransferType::Interrupt,
                                },
                                max_packet_size: endpoint.max_packet_size(),
                                interval: endpoint.interval(),
                            })
                            .collect(),
                    })
                    .collect();
            }
        }
    }

    DeviceDescriptor {
        bus_id: info.bus_id().to_string(),
        address: info.device_address(),
        port_chain: info.port_chain().to_vec(),
        vendor_id: info.vendor_id(),
        product_id: info.product_id(),
        class_code: info.class(),
        subclass_code: info.subclass(),
        protocol_code: info.protocol(),
        manufacturer: info.manufacturer_string().map(str::to_string),
        product: info.product_string().map(str::to_string),
        serial_number: info.serial_number().map(str::to_string),
        speed: info.speed().map(|speed| format!("{speed:?}")),
        interfaces,
    }
}

/// Selects a USB device by optional vendor, product, and serial.
///
/// Leaving `vendor_id` as `None` is useful for protocols identified by
/// interface class (fastboot), because Android vendors use many vendor IDs.
#[derive(Debug, Clone, Copy, Default)]
pub struct UsbSelector<'a> {
    pub vendor_id: Option<u16>,
    pub product_id: Option<u16>,
    pub serial: Option<&'a str>,
}

impl<'a> UsbSelector<'a> {
    #[must_use]
    pub const fn any(serial: Option<&'a str>) -> Self {
        Self {
            vendor_id: None,
            product_id: None,
            serial,
        }
    }

    #[must_use]
    pub const fn vendor(vendor_id: u16, product_id: Option<u16>, serial: Option<&'a str>) -> Self {
        Self {
            vendor_id: Some(vendor_id),
            product_id,
            serial,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct InterfaceMatch {
    number: u8,
    endpoint_in: u8,
    endpoint_out: u8,
    max_packet_in: usize,
}

/// Selects a device interface by its USB class fields. `None` is a wildcard.
#[derive(Debug, Clone, Copy, Default)]
pub struct InterfaceSelector {
    pub class: Option<u8>,
    pub subclass: Option<u8>,
    pub protocol: Option<u8>,
}

impl InterfaceSelector {
    #[must_use]
    pub const fn any() -> Self {
        Self {
            class: None,
            subclass: None,
            protocol: None,
        }
    }

    #[must_use]
    pub const fn fastboot() -> Self {
        Self {
            class: Some(0xff),
            subclass: Some(0x42),
            protocol: Some(0x03),
        }
    }

    fn matches(&self, interface: &nusb::descriptors::InterfaceDescriptor<'_>) -> bool {
        self.class.is_none_or(|class| interface.class() == class)
            && self
                .subclass
                .is_none_or(|subclass| interface.subclass() == subclass)
            && self
                .protocol
                .is_none_or(|protocol| interface.protocol() == protocol)
    }
}

/// Information about an opened USB interface and its bulk endpoints.
#[derive(Debug, Clone, Serialize)]
pub struct UsbSessionInfo {
    pub bus_id: String,
    pub address: u8,
    pub location: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub serial: Option<String>,
    pub product: Option<String>,
    pub interface_number: u8,
    pub endpoint_in: u8,
    pub endpoint_out: u8,
}

/// An opened USB session with bulk endpoints.
pub struct UsbSession {
    pub info: UsbSessionInfo,
    pub transport: UsbBulkTransport,
}

/// Opens the first matching device and claims a compatible interface.
///
/// On Linux this detaches the kernel driver from the selected interface. On
/// Windows the interface must already be bound to WinUSB; see the README.
pub fn open_interface(
    selector: UsbSelector<'_>,
    interface_selector: InterfaceSelector,
) -> Result<UsbSession> {
    let candidates: Vec<DeviceInfo> = nusb::list_devices()
        .wait()
        .map_err(usb_error)?
        .filter(|device| {
            selector
                .vendor_id
                .is_none_or(|vendor| device.vendor_id() == vendor)
                && selector
                    .product_id
                    .is_none_or(|product| device.product_id() == product)
                && selector.serial.is_none_or(|serial| {
                    device.serial_number().is_some_and(|value| value == serial)
                })
        })
        .collect();

    if candidates.is_empty() {
        return Err(Error::NotFound(format!(
            "no USB device matched {}{}",
            selector.vendor_id.map_or_else(
                || "any vendor".to_string(),
                |vendor| format!("{vendor:04x}")
            ),
            selector
                .product_id
                .map_or_else(String::new, |product| format!(":{product:04x}")),
        )));
    }

    let mut selected: Option<(DeviceInfo, nusb::Device, InterfaceMatch)> = None;
    let mut open_errors = Vec::new();

    for device_info in candidates {
        let device = match device_info.open().wait() {
            Ok(device) => device,
            Err(error) => {
                open_errors.push(format!(
                    "{}:{:03}: {error}",
                    device_info.bus_id(),
                    device_info.device_address()
                ));
                continue;
            }
        };

        if device.active_configuration().is_err() {
            if let Some(configuration) = device.configurations().next() {
                let _ = device
                    .set_configuration(configuration.configuration_value())
                    .wait();
            }
        }

        let configuration = match device.active_configuration() {
            Ok(configuration) => configuration,
            Err(error) => {
                open_errors.push(format!(
                    "{}:{:03}: {error}",
                    device_info.bus_id(),
                    device_info.device_address()
                ));
                continue;
            }
        };

        let Some(interface_descriptor) = configuration.interface_alt_settings().find(|interface| {
            interface.alternate_setting() == 0 && interface_selector.matches(interface)
        }) else {
            continue;
        };

        let mut endpoint_in = None;
        let mut endpoint_out = None;
        let mut max_packet_in = 64usize;

        for endpoint in interface_descriptor.endpoints() {
            if endpoint.transfer_type() != TransferType::Bulk {
                continue;
            }
            match endpoint.direction() {
                Direction::In => {
                    if endpoint_in.is_none() {
                        endpoint_in = Some(endpoint.address());
                        max_packet_in = endpoint.max_packet_size().max(1);
                    }
                }
                Direction::Out => {
                    endpoint_out.get_or_insert(endpoint.address());
                }
            }
        }

        let (Some(endpoint_in), Some(endpoint_out)) = (endpoint_in, endpoint_out) else {
            continue;
        };

        let interface_match = InterfaceMatch {
            number: interface_descriptor.interface_number(),
            endpoint_in,
            endpoint_out,
            max_packet_in,
        };

        if selected.is_some() {
            return Err(Error::InvalidInput(
                "multiple USB devices matched the requested interface; select one by serial".into(),
            ));
        }
        selected = Some((device_info, device, interface_match));
    }

    let Some((device_info, device, interface_match)) = selected else {
        let details = if open_errors.is_empty() {
            String::new()
        } else {
            format!(" Open errors: {}", open_errors.join("; "))
        };
        return Err(Error::Protocol(format!(
            "no interface matched class={:?} subclass={:?} protocol={:?}.{}{}",
            interface_selector.class,
            interface_selector.subclass,
            interface_selector.protocol,
            details,
            driver_hint()
        )));
    };

    let interface = device
        .detach_and_claim_interface(interface_match.number)
        .wait()
        .map_err(|error| {
            Error::Usb(format!(
                "could not claim interface {}: {error}.{}",
                interface_match.number,
                driver_hint()
            ))
        })?;

    let mut in_endpoint = interface
        .endpoint::<Bulk, In>(interface_match.endpoint_in)
        .map_err(usb_error)?;
    let mut out_endpoint = interface
        .endpoint::<Bulk, Out>(interface_match.endpoint_out)
        .map_err(usb_error)?;
    let _ = in_endpoint.clear_halt().wait();
    let _ = out_endpoint.clear_halt().wait();

    let info = UsbSessionInfo {
        bus_id: device_info.bus_id().to_string(),
        address: device_info.device_address(),
        location: deviceforge_core::format_location(
            device_info.bus_id(),
            device_info.port_chain(),
            device_info.device_address(),
        ),
        vendor_id: device_info.vendor_id(),
        product_id: device_info.product_id(),
        serial: device_info.serial_number().map(str::to_string),
        product: device_info.product_string().map(str::to_string),
        interface_number: interface_match.number,
        endpoint_in: interface_match.endpoint_in,
        endpoint_out: interface_match.endpoint_out,
    };

    let transport = UsbBulkTransport {
        _interface: interface,
        endpoint_in: in_endpoint,
        endpoint_out: out_endpoint,
        timeout: DEFAULT_TIMEOUT,
        max_packet_in: interface_match.max_packet_in,
        pending: VecDeque::new(),
    };

    Ok(UsbSession { info, transport })
}

/// Blocking bulk transport over a claimed USB interface.
pub struct UsbBulkTransport {
    _interface: nusb::Interface,
    endpoint_in: nusb::Endpoint<Bulk, In>,
    endpoint_out: nusb::Endpoint<Bulk, Out>,
    timeout: Duration,
    max_packet_in: usize,
    pending: VecDeque<u8>,
}

impl UsbBulkTransport {
    #[must_use]
    pub fn timeout(&self) -> Duration {
        self.timeout
    }

    pub fn set_timeout(&mut self, timeout: Duration) {
        self.timeout = timeout;
    }

    pub fn clear_halt_best_effort(&mut self) {
        let _ = self.endpoint_in.clear_halt().wait();
        let _ = self.endpoint_out.clear_halt().wait();
    }
}

impl ByteTransport for UsbBulkTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<()> {
        for chunk in data.chunks(WRITE_CHUNK) {
            let buffer: Buffer = chunk.to_vec().into();
            let completion = self.endpoint_out.transfer_blocking(buffer, self.timeout);
            if let Err(error) = completion.status {
                return Err(match error {
                    TransferError::Cancelled => {
                        Error::Timeout("bulk OUT transfer cancelled or timed out".into())
                    }
                    other => Error::Usb(format!("bulk OUT transfer failed: {other}")),
                });
            }
            if completion.actual_len != chunk.len() {
                return Err(Error::Protocol(format!(
                    "short USB write: sent {} of {} bytes",
                    completion.actual_len,
                    chunk.len()
                )));
            }
        }
        Ok(())
    }

    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }

        if !self.pending.is_empty() {
            let copied = self.pending.len().min(buffer.len());
            for slot in &mut buffer[..copied] {
                *slot = self.pending.pop_front().expect("pending is not empty");
            }
            return Ok(copied);
        }

        let requested = buffer
            .len()
            .div_ceil(self.max_packet_in)
            .max(1)
            .saturating_mul(self.max_packet_in);
        let completion = self
            .endpoint_in
            .transfer_blocking(Buffer::new(requested), self.timeout);

        match completion.status {
            Ok(()) => {
                let actual = completion.actual_len;
                let copied = actual.min(buffer.len());
                buffer[..copied].copy_from_slice(&completion.buffer[..copied]);
                if actual > copied {
                    self.pending.extend(&completion.buffer[copied..actual]);
                }
                Ok(copied)
            }
            Err(TransferError::Cancelled) => Err(Error::Timeout(
                "bulk IN transfer cancelled or timed out".into(),
            )),
            Err(error) => Err(Error::Usb(format!("bulk IN transfer failed: {error}"))),
        }
    }
}

fn usb_error(error: nusb::Error) -> Error {
    Error::Usb(error.to_string())
}

fn driver_hint() -> &'static str {
    #[cfg(windows)]
    {
        " On Windows the interface must be bound to the WinUSB driver (for example with Zadig)."
    }
    #[cfg(target_os = "linux")]
    {
        " On Linux check udev permissions for the device."
    }
    #[cfg(target_os = "macos")]
    {
        " On macOS no driver installation is normally required."
    }
    #[cfg(not(any(windows, target_os = "linux", target_os = "macos")))]
    {
        ""
    }
}
