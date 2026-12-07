use std::env;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

use deviceforge_core::{Error, Reporter, Result};
use serde::Serialize;

use super::sync;

const DEFAULT_PORT: u16 = 5037;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const DEFAULT_IO_TIMEOUT: Duration = Duration::from_secs(120);
const MAX_PAYLOAD: usize = 64 * 1024 * 1024;

#[derive(Debug, Clone, Serialize)]
pub struct AdbDevice {
    pub serial: String,
    pub state: String,
    pub product: Option<String>,
    pub model: Option<String>,
    pub device: Option<String>,
    pub transport_id: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ShellOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
}

/// Client for the local ADB server.
#[derive(Debug, Clone)]
pub struct AdbClient {
    addr: SocketAddr,
    timeout: Duration,
}

impl AdbClient {
    /// Uses `ANDROID_ADB_SERVER_ADDRESS` and `ANDROID_ADB_SERVER_PORT` when set.
    pub fn connect() -> Result<Self> {
        let host =
            env::var("ANDROID_ADB_SERVER_ADDRESS").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("ANDROID_ADB_SERVER_PORT")
            .ok()
            .and_then(|value| value.parse::<u16>().ok())
            .unwrap_or(DEFAULT_PORT);

        let addr = (host.as_str(), port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| {
                Error::Transport(format!("could not resolve ADB server {host}:{port}"))
            })?;

        Ok(Self {
            addr,
            timeout: DEFAULT_IO_TIMEOUT,
        })
    }

    #[must_use]
    pub fn with_addr(addr: SocketAddr) -> Self {
        Self {
            addr,
            timeout: DEFAULT_IO_TIMEOUT,
        }
    }

    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    fn stream(&self) -> Result<TcpStream> {
        let stream = TcpStream::connect_timeout(&self.addr, CONNECT_TIMEOUT).map_err(|error| {
            Error::Transport(format!(
                "could not connect to the ADB server at {}: {error}. Start it with 'adb start-server'.",
                self.addr
            ))
        })?;
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));
        Ok(stream)
    }

    /// Returns the server protocol version (for example 41).
    pub fn version(&self) -> Result<u32> {
        let mut stream = self.stream()?;
        send_request(&mut stream, "host:version")?;
        read_okay(&mut stream)?;
        let payload = read_payload(&mut stream)?;
        u32::from_str_radix(payload.trim(), 16)
            .map_err(|_| Error::Protocol(format!("unexpected ADB server version: {payload:?}")))
    }

    pub fn devices(&self) -> Result<Vec<AdbDevice>> {
        let mut stream = self.stream()?;
        send_request(&mut stream, "host:devices-l")?;
        read_okay(&mut stream)?;
        let payload = read_payload(&mut stream)?;
        Ok(parse_devices(&payload))
    }

    /// Connects a TCP ADB device through the local server.
    pub fn connect_to(&self, address: &str) -> Result<String> {
        Self::validate_endpoint(address)?;
        let mut stream = self.stream()?;
        send_request(&mut stream, &format!("host:connect:{address}"))?;
        read_okay(&mut stream)?;
        read_payload(&mut stream)
    }

    /// Disconnects a TCP ADB device through the local server. USB devices are
    /// disconnected by unplugging them or by the server's transport lifecycle.
    pub fn disconnect(&self, address: &str) -> Result<()> {
        Self::validate_endpoint(address)?;
        let mut stream = self.stream()?;
        send_request(&mut stream, &format!("host:disconnect:{address}"))?;
        read_okay(&mut stream)?;
        Ok(())
    }

    fn validate_endpoint(address: &str) -> Result<()> {
        if address.is_empty()
            || !address.contains(':')
            || address
                .chars()
                .any(|character| character.is_whitespace() || character.is_control())
        {
            return Err(Error::InvalidInput(format!(
                "invalid network ADB endpoint: {address:?}; expected host:port"
            )));
        }
        Ok(())
    }

    pub(crate) fn open_transport(&self, serial: &str) -> Result<TcpStream> {
        if serial.is_empty() || serial.contains('\0') {
            return Err(Error::InvalidInput(format!(
                "invalid ADB serial: {serial:?}"
            )));
        }
        let mut stream = self.stream()?;
        send_request(&mut stream, &format!("host:transport:{serial}"))?;
        read_okay(&mut stream)?;
        Ok(stream)
    }

    pub(crate) fn service(&self, serial: &str, service: &str) -> Result<TcpStream> {
        let mut stream = self.open_transport(serial)?;
        send_request(&mut stream, service)?;
        read_okay(&mut stream)?;
        Ok(stream)
    }

    pub(crate) fn open_sync(&self, serial: &str) -> Result<TcpStream> {
        self.service(serial, "sync:")
    }

    /// Executes a shell command using shell protocol v2, with a plain `shell:`
    /// fallback for old ADB servers.
    pub fn shell(&self, serial: &str, command: &str) -> Result<ShellOutput> {
        match self.shell_v2(serial, command) {
            Ok(output) => Ok(output),
            Err(Error::Transport(_)) => self.shell_plain(serial, command),
            Err(error) => Err(error),
        }
    }

    fn shell_v2(&self, serial: &str, command: &str) -> Result<ShellOutput> {
        let mut stream = self.service(serial, &format!("shell,v2,raw:{command}"))?;
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let mut exit_code = None;

        loop {
            let mut id = [0u8; 1];
            match stream.read(&mut id) {
                Ok(0) => break,
                Ok(_) => {}
                Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => break,
                Err(error) => return Err(error.into()),
            }

            // A server without shell v2 returns raw text. Preserve the first
            // byte and treat the remainder as stdout.
            if !(1..=3).contains(&id[0]) {
                stdout.push(id[0]);
                stream.read_to_end(&mut stdout)?;
                break;
            }

            let length = read_u32_le(&mut stream)? as usize;
            if length > 16 * 1024 * 1024 {
                return Err(Error::Protocol(format!(
                    "shell v2 frame too large: {length} bytes"
                )));
            }
            let mut data = vec![0u8; length];
            stream.read_exact(&mut data)?;

            match id[0] {
                1 => stdout.extend_from_slice(&data),
                2 => stderr.extend_from_slice(&data),
                3 => exit_code = data.first().map(|value| i32::from(*value)),
                _ => {}
            }
        }

        Ok(ShellOutput {
            stdout: String::from_utf8_lossy(&stdout).to_string(),
            stderr: String::from_utf8_lossy(&stderr).to_string(),
            exit_code,
        })
    }

    fn shell_plain(&self, serial: &str, command: &str) -> Result<ShellOutput> {
        let mut stream = self.service(serial, &format!("shell:{command}"))?;
        let mut output = Vec::new();
        stream.read_to_end(&mut output)?;
        Ok(ShellOutput {
            stdout: String::from_utf8_lossy(&output).to_string(),
            stderr: String::new(),
            exit_code: None,
        })
    }

    pub fn reboot(&self, serial: &str, target: Option<&str>) -> Result<()> {
        let target = target.unwrap_or("").trim();
        if !target
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || matches!(character, '-' | '_'))
        {
            return Err(Error::InvalidInput(format!(
                "invalid ADB reboot target: {target}"
            )));
        }
        let _stream = self.service(serial, &format!("reboot:{target}"))?;
        Ok(())
    }

    pub fn push(
        &self,
        serial: &str,
        local: &Path,
        remote: &str,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        sync::push(self, serial, local, remote, reporter)
    }

    pub fn pull(
        &self,
        serial: &str,
        remote: &str,
        local: &Path,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        sync::pull(self, serial, remote, local, reporter)
    }
}

fn send_request(stream: &mut TcpStream, request: &str) -> Result<()> {
    if request.len() > 0xffff {
        return Err(Error::InvalidInput("ADB request too long".into()));
    }
    let header = format!("{:04x}", request.len());
    stream.write_all(header.as_bytes())?;
    stream.write_all(request.as_bytes())?;
    stream.flush()?;
    Ok(())
}

fn read_okay(stream: &mut TcpStream) -> Result<()> {
    let mut status = [0u8; 4];
    stream.read_exact(&mut status)?;
    match &status {
        b"OKAY" => Ok(()),
        b"FAIL" => {
            let message = read_payload(stream).unwrap_or_default();
            Err(Error::Transport(format!("ADB server: {message}")))
        }
        _ => Err(Error::Protocol(format!(
            "unexpected ADB response: {:?}",
            String::from_utf8_lossy(&status)
        ))),
    }
}

fn read_payload(stream: &mut TcpStream) -> Result<String> {
    let mut length_bytes = [0u8; 4];
    stream.read_exact(&mut length_bytes)?;
    let length_text = std::str::from_utf8(&length_bytes)
        .map_err(|_| Error::Protocol("ADB length prefix is not UTF-8".into()))?;
    let length = usize::from_str_radix(length_text, 16)
        .map_err(|_| Error::Protocol(format!("invalid ADB length prefix: {length_text:?}")))?;
    if length > MAX_PAYLOAD {
        return Err(Error::Protocol(format!(
            "ADB payload of {length} bytes exceeds the limit"
        )));
    }
    let mut data = vec![0u8; length];
    stream.read_exact(&mut data)?;
    String::from_utf8(data)
        .map_err(|_| Error::Protocol("ADB server returned non-UTF-8 text".into()))
}

fn read_u32_le(stream: &mut TcpStream) -> Result<u32> {
    let mut bytes = [0u8; 4];
    stream.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

/// Parses `host:devices-l` output.
#[must_use]
pub fn parse_devices(output: &str) -> Vec<AdbDevice> {
    let mut devices = Vec::new();
    for line in output.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.split_whitespace();
        let Some(serial) = parts.next() else {
            continue;
        };
        let Some(state) = parts.next() else {
            continue;
        };

        let mut device = AdbDevice {
            serial: serial.to_string(),
            state: state.to_string(),
            product: None,
            model: None,
            device: None,
            transport_id: None,
        };

        for part in parts {
            let Some((key, value)) = part.split_once(':') else {
                continue;
            };
            let value = value.to_string();
            match key {
                "product" => device.product = Some(value),
                "model" => device.model = Some(value),
                "device" => device.device = Some(value),
                "transport_id" => device.transport_id = Some(value),
                _ => {}
            }
        }

        devices.push(device);
    }
    devices
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_devices_l() {
        let output =
            "R58M123ABC\tdevice product:beyond1 model:SM_G973F device:beyond1 transport_id:3\n\
                      192.168.1.20:5555\tdevice product:foo model:Bar device:baz transport_id:4\n\
                      OFFLINE123\toffline transport_id:5\n";
        let devices = parse_devices(output);
        assert_eq!(devices.len(), 3);
        assert_eq!(devices[0].serial, "R58M123ABC");
        assert_eq!(devices[0].state, "device");
        assert_eq!(devices[0].model.as_deref(), Some("SM_G973F"));
        assert_eq!(devices[0].transport_id.as_deref(), Some("3"));
        assert_eq!(devices[2].state, "offline");
    }
}
