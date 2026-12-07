//! Qualcomm Emergency Download (EDL) / Sahara negotiation.
//!
//! Scope: detection, Sahara hello exchange, and reading the first image
//! request. Firehose programming is not implemented; no image is uploaded and
//! no partition is modified.

mod protocol;
mod session;

use std::time::Duration;

use deviceforge_core::{ByteTransport, Error, Result};
use serde::Serialize;

pub use protocol::{QualcommEdlProtocol, METADATA};
pub use session::SaharaDevice;

pub const QUALCOMM_VENDOR: u16 = 0x05c6;
pub const EDL_PRODUCT: u16 = 0x9008;
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

pub const SAHARA_HELLO: u32 = 0x01;
pub const SAHARA_HELLO_RESPONSE: u32 = 0x02;
pub const SAHARA_READ_DATA: u32 = 0x03;
pub const SAHARA_END_IMAGE_TX: u32 = 0x04;
pub const SAHARA_DONE: u32 = 0x05;
pub const SAHARA_COMMAND_READY: u32 = 0x0b;
pub const SAHARA_EXECUTE: u32 = 0x0d;

const HELLO_LENGTH: usize = 48;
const MAX_PACKET_LENGTH: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SaharaMode {
    ImageTransfer,
    MemoryDebug,
    Unknown(u32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SaharaHello {
    pub version: u32,
    pub version_min: u32,
    pub max_cmd_len: u32,
    pub mode: SaharaMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum SaharaRequest {
    ReadData {
        image_id: u32,
        offset: u32,
        length: u32,
    },
    Execute {
        command: u32,
    },
    Done,
    CommandReady,
    ImageTransferEnd,
    Other {
        command: u32,
        length: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SaharaNegotiation {
    pub hello: SaharaHello,
    pub request: Option<SaharaRequest>,
}

/// Performs the Sahara hello exchange on an already-open transport.
///
/// The device normally asks for a Firehose image after this exchange. The
/// request is reported but never fulfilled by this release.
pub fn negotiate<T: ByteTransport>(transport: &mut T) -> Result<SaharaNegotiation> {
    let mut hello_packet = [0u8; HELLO_LENGTH];
    transport.read_exact(&mut hello_packet)?;

    let command = read_u32(&hello_packet[0..4]);
    let length = read_u32(&hello_packet[4..8]);

    if command != SAHARA_HELLO {
        return Err(Error::Protocol(format!(
            "expected SAHARA_HELLO (0x01), received 0x{command:02x}"
        )));
    }
    if !(HELLO_LENGTH as u32..=MAX_PACKET_LENGTH as u32).contains(&length) {
        return Err(Error::Protocol(format!(
            "invalid Sahara hello length: {length}"
        )));
    }
    if length as usize > HELLO_LENGTH {
        let mut extra = vec![0u8; length as usize - HELLO_LENGTH];
        transport.read_exact(&mut extra)?;
    }

    let hello = SaharaHello {
        version: read_u32(&hello_packet[8..12]),
        version_min: read_u32(&hello_packet[12..16]),
        max_cmd_len: read_u32(&hello_packet[16..20]),
        mode: match read_u32(&hello_packet[20..24]) {
            0 => SaharaMode::ImageTransfer,
            1 => SaharaMode::MemoryDebug,
            other => SaharaMode::Unknown(other),
        },
    };

    write_hello_response(transport)?;

    let request = match read_request(transport) {
        Ok(request) => Some(request),
        Err(Error::Timeout(_)) => None,
        Err(error) => return Err(error),
    };

    Ok(SaharaNegotiation { hello, request })
}

fn write_hello_response<T: ByteTransport>(transport: &mut T) -> Result<()> {
    let mut packet = [0u8; HELLO_LENGTH];
    packet[0..4].copy_from_slice(&SAHARA_HELLO_RESPONSE.to_le_bytes());
    packet[4..8].copy_from_slice(&(HELLO_LENGTH as u32).to_le_bytes());
    packet[8..12].copy_from_slice(&2u32.to_le_bytes());
    packet[12..16].copy_from_slice(&1u32.to_le_bytes());
    packet[16..20].copy_from_slice(&0x4000u32.to_le_bytes());
    packet[20..24].copy_from_slice(&0u32.to_le_bytes());
    transport.write_all(&packet)
}

fn read_request<T: ByteTransport>(transport: &mut T) -> Result<SaharaRequest> {
    let mut header = [0u8; 8];
    transport.read_exact(&mut header)?;
    let command = read_u32(&header[0..4]);
    let length = read_u32(&header[4..8]);

    if !(8..=MAX_PACKET_LENGTH as u32).contains(&length) {
        return Err(Error::Protocol(format!(
            "invalid Sahara packet length: {length}"
        )));
    }

    let mut body = vec![0u8; length as usize - 8];
    transport.read_exact(&mut body)?;

    Ok(match command {
        SAHARA_READ_DATA => {
            if body.len() < 12 {
                return Err(Error::Protocol("truncated SAHARA_READ_DATA".into()));
            }
            SaharaRequest::ReadData {
                image_id: read_u32(&body[0..4]),
                offset: read_u32(&body[4..8]),
                length: read_u32(&body[8..12]),
            }
        }
        SAHARA_DONE => SaharaRequest::Done,
        SAHARA_COMMAND_READY => SaharaRequest::CommandReady,
        SAHARA_END_IMAGE_TX => SaharaRequest::ImageTransferEnd,
        SAHARA_EXECUTE => SaharaRequest::Execute {
            command: body.first_chunk::<4>().map_or(0, |bytes| read_u32(bytes)),
        },
        other => SaharaRequest::Other {
            command: other,
            length,
        },
    })
}

fn read_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().expect("fixed-width slice"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_testing::{MockTransport, ReadStep};

    fn hello_packet(version: u32, mode: u32) -> Vec<u8> {
        let mut packet = vec![0u8; HELLO_LENGTH];
        packet[0..4].copy_from_slice(&SAHARA_HELLO.to_le_bytes());
        packet[4..8].copy_from_slice(&(HELLO_LENGTH as u32).to_le_bytes());
        packet[8..12].copy_from_slice(&version.to_le_bytes());
        packet[12..16].copy_from_slice(&1u32.to_le_bytes());
        packet[16..20].copy_from_slice(&0x4000u32.to_le_bytes());
        packet[20..24].copy_from_slice(&mode.to_le_bytes());
        packet
    }

    fn read_data_packet(image_id: u32, offset: u32, length: u32) -> Vec<u8> {
        let mut packet = vec![0u8; 20];
        packet[0..4].copy_from_slice(&SAHARA_READ_DATA.to_le_bytes());
        packet[4..8].copy_from_slice(&20u32.to_le_bytes());
        packet[8..12].copy_from_slice(&image_id.to_le_bytes());
        packet[12..16].copy_from_slice(&offset.to_le_bytes());
        packet[16..20].copy_from_slice(&length.to_le_bytes());
        packet
    }

    #[test]
    fn negotiates_hello_and_reports_read_data() {
        let mut transport = MockTransport::new(vec![
            ReadStep::Data(hello_packet(2, 0)),
            ReadStep::Data(read_data_packet(13, 0, 4096)),
        ]);

        let result = negotiate(&mut transport).expect("negotiation");
        assert_eq!(result.hello.version, 2);
        assert_eq!(result.hello.mode, SaharaMode::ImageTransfer);
        assert_eq!(
            result.request,
            Some(SaharaRequest::ReadData {
                image_id: 13,
                offset: 0,
                length: 4096
            })
        );

        let written = transport.written();
        assert_eq!(written.len(), HELLO_LENGTH);
        assert_eq!(read_u32(&written[0..4]), SAHARA_HELLO_RESPONSE);
        assert_eq!(read_u32(&written[8..12]), 2);
    }

    #[test]
    fn reports_missing_request_after_timeout() {
        let mut transport =
            MockTransport::new(vec![ReadStep::Data(hello_packet(2, 1)), ReadStep::Timeout]);
        let result = negotiate(&mut transport).expect("hello should succeed");
        assert_eq!(result.hello.mode, SaharaMode::MemoryDebug);
        assert_eq!(result.request, None);
    }

    #[test]
    fn rejects_wrong_hello_command() {
        let mut packet = hello_packet(2, 0);
        packet[0..4].copy_from_slice(&0x99u32.to_le_bytes());
        let mut transport = MockTransport::new(vec![ReadStep::Data(packet)]);
        let error = negotiate(&mut transport).unwrap_err();
        assert!(error.to_string().contains("SAHARA_HELLO"));
    }

    #[test]
    fn rejects_truncated_request() {
        let mut transport = MockTransport::new(vec![
            ReadStep::Data(hello_packet(2, 0)),
            ReadStep::Data(vec![0x03, 0x00, 0x00, 0x00, 0x14, 0x00, 0x00, 0x00]),
            ReadStep::Closed,
        ]);
        let error = negotiate(&mut transport).unwrap_err();
        assert!(error.to_string().contains("closed"));
    }

    #[test]
    fn reports_other_sahara_commands() {
        let mut packet = vec![0u8; 8];
        packet[0..4].copy_from_slice(&SAHARA_DONE.to_le_bytes());
        packet[4..8].copy_from_slice(&8u32.to_le_bytes());
        let mut transport = MockTransport::new(vec![
            ReadStep::Data(hello_packet(2, 0)),
            ReadStep::Data(packet),
        ]);
        let result = negotiate(&mut transport).unwrap();
        assert_eq!(result.request, Some(SaharaRequest::Done));
    }
}
