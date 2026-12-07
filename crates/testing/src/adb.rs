use std::io::{Read, Write};
use std::net::TcpStream;

/// Reads one ADB length-prefixed request from the stream.
pub fn read_request(stream: &mut TcpStream) -> std::io::Result<String> {
    let mut header = [0u8; 4];
    stream.read_exact(&mut header)?;
    let header = std::str::from_utf8(&header)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let length = usize::from_str_radix(header, 16)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
    let mut payload = vec![0u8; length];
    stream.read_exact(&mut payload)?;
    String::from_utf8(payload)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

pub fn write_okay(stream: &mut TcpStream) -> std::io::Result<()> {
    stream.write_all(b"OKAY")
}

pub fn write_fail(stream: &mut TcpStream, message: &str) -> std::io::Result<()> {
    stream.write_all(b"FAIL")?;
    stream.write_all(format!("{:04x}", message.len()).as_bytes())?;
    stream.write_all(message.as_bytes())
}

pub fn write_payload(stream: &mut TcpStream, payload: &str) -> std::io::Result<()> {
    stream.write_all(format!("{:04x}", payload.len()).as_bytes())?;
    stream.write_all(payload.as_bytes())
}
