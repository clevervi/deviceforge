use std::io::{Cursor, Read};

use deviceforge_core::{ByteTransport, Error, LogLevel, Progress, Reporter, Result};

/// Maximum fastboot command length from the public protocol specification.
const MAX_COMMAND_LEN: usize = 64;
const READ_CHUNK: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseKind {
    Okay,
    Data,
    Fail,
}

#[derive(Debug, Clone)]
pub struct Response {
    pub kind: ResponseKind,
    pub payload: String,
    pub info: Vec<String>,
}

/// Fastboot wire protocol over any [`ByteTransport`].
pub struct Fastboot<T: ByteTransport> {
    transport: T,
}

impl<T: ByteTransport> Fastboot<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// Sends one command and reads the terminal response.
    pub fn command(&mut self, command: &str, reporter: &dyn Reporter) -> Result<Response> {
        if command.is_empty() {
            return Err(Error::InvalidInput("empty fastboot command".into()));
        }
        if command.len() > MAX_COMMAND_LEN {
            return Err(Error::InvalidInput(format!(
                "fastboot command is {} bytes; the maximum is {MAX_COMMAND_LEN}",
                command.len()
            )));
        }

        tracing::debug!(command, "sending fastboot command");
        self.transport.write_all(command.as_bytes())?;
        let response = self.read_response(reporter)?;

        if response.kind == ResponseKind::Fail {
            return Err(Error::Protocol(format!(
                "fastboot rejected '{command}': {}",
                response.payload
            )));
        }
        Ok(response)
    }

    fn read_response(&mut self, reporter: &dyn Reporter) -> Result<Response> {
        let mut info = Vec::new();

        for _ in 0..64 {
            let mut buffer = [0u8; 256];
            let read = self.transport.read(&mut buffer)?;
            if read == 0 {
                return Err(Error::Protocol(
                    "the device closed the fastboot connection unexpectedly".into(),
                ));
            }

            let text = String::from_utf8_lossy(&buffer[..read])
                .trim_end_matches(['\0', '\n', '\r'])
                .to_string();

            if let Some(message) = text.strip_prefix("INFO") {
                let message = message.trim().to_string();
                if !message.is_empty() {
                    reporter.log(LogLevel::Info, &message);
                    info.push(message);
                }
                continue;
            }

            if let Some(payload) = text.strip_prefix("OKAY") {
                return Ok(Response {
                    kind: ResponseKind::Okay,
                    payload: payload.trim().to_string(),
                    info,
                });
            }

            if let Some(payload) = text.strip_prefix("DATA") {
                return Ok(Response {
                    kind: ResponseKind::Data,
                    payload: payload.trim().to_string(),
                    info,
                });
            }

            if let Some(payload) = text.strip_prefix("FAIL") {
                return Ok(Response {
                    kind: ResponseKind::Fail,
                    payload: payload.trim().to_string(),
                    info,
                });
            }

            return Err(Error::Protocol(format!(
                "unknown fastboot response: {text:?}"
            )));
        }

        Err(Error::Protocol(
            "too many INFO packets from the bootloader".into(),
        ))
    }

    pub fn getvar(&mut self, name: &str, reporter: &dyn Reporter) -> Result<String> {
        if name.is_empty()
            || !name.chars().all(|character| {
                character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | ':')
            })
        {
            return Err(Error::InvalidInput(format!(
                "invalid fastboot variable: {name}"
            )));
        }

        let response = self.command(&format!("getvar:{name}"), reporter)?;
        if response.kind == ResponseKind::Data {
            return Err(Error::Protocol(format!(
                "getvar:{name} returned DATA instead of a value"
            )));
        }

        if !response.payload.is_empty() {
            return Ok(response.payload);
        }
        Ok(response.info.last().cloned().unwrap_or_default())
    }

    /// Reads `max-download-size`. A bootloader that does not expose the
    /// variable is not treated as a fatal error.
    pub fn max_download_size(&mut self, reporter: &dyn Reporter) -> Result<Option<u64>> {
        let raw = match self.getvar("max-download-size", reporter) {
            Ok(value) => value,
            Err(Error::Protocol(_)) => return Ok(None),
            Err(error) => return Err(error),
        };
        let raw = raw.trim();
        if raw.is_empty() {
            return Ok(None);
        }

        let cleaned = raw
            .strip_prefix("0x")
            .or_else(|| raw.strip_prefix("0X"))
            .unwrap_or(raw);

        let parsed = if raw.len() > 8 && raw.chars().all(|character| character.is_ascii_digit()) {
            raw.parse::<u64>().ok()
        } else {
            u64::from_str_radix(cleaned, 16)
                .ok()
                .or_else(|| raw.parse::<u64>().ok())
        };

        match parsed {
            Some(value) if value > 0 => Ok(Some(value)),
            _ => Ok(None),
        }
    }

    pub fn download_bytes(&mut self, data: &[u8], reporter: &dyn Reporter) -> Result<()> {
        let mut cursor = Cursor::new(data);
        self.download_reader(&mut cursor, data.len() as u64, reporter)
    }

    /// Streams `size` bytes without loading the image into memory.
    pub fn download_reader<R: Read + ?Sized>(
        &mut self,
        reader: &mut R,
        size: u64,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        if size == 0 {
            return Err(Error::InvalidInput("cannot send a zero-byte image".into()));
        }
        if size > u32::MAX as u64 {
            return Err(Error::InvalidInput(format!(
                "image is {size} bytes; fastboot accepts at most {} bytes per download",
                u32::MAX
            )));
        }

        let response = self.command(&format!("download:{size:08x}"), reporter)?;
        if response.kind != ResponseKind::Data {
            return Err(Error::Protocol(format!(
                "expected DATA after download, received {:?}",
                response.kind
            )));
        }

        reporter.log(
            LogLevel::Info,
            &format!("sending {} image", deviceforge_core::format_bytes(size)),
        );

        let mut buffer = vec![0u8; READ_CHUNK];
        let mut remaining = size;
        let mut sent = 0u64;

        while remaining > 0 {
            if reporter.is_cancelled() {
                return Err(Error::Cancelled(
                    "image upload cancelled before completion".into(),
                ));
            }
            let wanted = remaining.min(buffer.len() as u64) as usize;
            let read = reader.read(&mut buffer[..wanted])?;
            if read == 0 {
                return Err(Error::InvalidInput(format!(
                    "image ended early ({sent} of {size} bytes)"
                )));
            }
            self.transport.write_all(&buffer[..read])?;
            remaining -= read as u64;
            sent += read as u64;
            reporter.progress(&Progress::new("Sending image", sent, Some(size)));
        }

        if reporter.is_cancelled() {
            return Err(Error::Cancelled(
                "image upload cancelled before the flash command".into(),
            ));
        }

        let response = self.read_response(reporter)?;
        if response.kind != ResponseKind::Okay {
            return Err(Error::Protocol(format!(
                "bootloader did not confirm the download: {:?} {}",
                response.kind, response.payload
            )));
        }
        Ok(())
    }

    pub fn flash_bytes(
        &mut self,
        partition: &str,
        data: &[u8],
        reporter: &dyn Reporter,
    ) -> Result<()> {
        let mut cursor = Cursor::new(data);
        self.flash_reader(partition, &mut cursor, data.len() as u64, reporter)
    }

    pub fn flash_reader<R: Read + ?Sized>(
        &mut self,
        partition: &str,
        reader: &mut R,
        size: u64,
        reporter: &dyn Reporter,
    ) -> Result<()> {
        validate_partition_name(partition)?;
        self.download_reader(reader, size, reporter)?;
        self.command(&format!("flash:{partition}"), reporter)?;
        Ok(())
    }

    pub fn erase(&mut self, partition: &str, reporter: &dyn Reporter) -> Result<()> {
        validate_partition_name(partition)?;
        self.command(&format!("erase:{partition}"), reporter)?;
        Ok(())
    }

    pub fn reboot(&mut self, target: Option<&str>, reporter: &dyn Reporter) -> Result<()> {
        let command = match target.map(str::trim).filter(|target| !target.is_empty()) {
            None => "reboot".to_string(),
            Some("bootloader") => "reboot-bootloader".to_string(),
            Some(target) => {
                if !target.chars().all(|character| {
                    character.is_ascii_alphanumeric() || matches!(character, '-' | '_')
                }) {
                    return Err(Error::InvalidInput(format!(
                        "invalid reboot target: {target}"
                    )));
                }
                format!("reboot-{target}")
            }
        };
        self.command(&command, reporter)?;
        Ok(())
    }

    pub fn oem(&mut self, args: &[String], reporter: &dyn Reporter) -> Result<String> {
        if args.is_empty() {
            return Err(Error::InvalidInput(
                "at least one argument is required for 'oem'".into(),
            ));
        }
        let command = format!("oem {}", args.join(" "));
        let response = self.command(&command, reporter)?;
        Ok(response.payload)
    }
}

/// Validates a fastboot partition name before it is interpolated into a
/// protocol command.
pub fn validate_partition_name(partition: &str) -> Result<()> {
    if partition.is_empty()
        || !partition.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.')
        })
    {
        return Err(Error::InvalidInput(format!(
            "invalid partition name: {partition:?}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use deviceforge_core::NullReporter;
    use deviceforge_testing::{MockTransport, ReadStep};

    #[test]
    fn getvar_reads_okay_and_writes_command() {
        let mut fastboot = Fastboot::new(MockTransport::from_responses(&[b"OKAY0.4"]));
        let value = fastboot.getvar("version", &NullReporter).expect("getvar");
        assert_eq!(value, "0.4");
        assert_eq!(fastboot.transport_mut().written(), b"getvar:version");
    }

    #[test]
    fn getvar_processes_info_before_okay() {
        let mut fastboot = Fastboot::new(MockTransport::from_responses(&[
            b"INFOloading",
            b"OKAYvalue",
        ]));
        assert_eq!(fastboot.getvar("product", &NullReporter).unwrap(), "value");
    }

    #[test]
    fn fail_becomes_error() {
        let mut fastboot =
            Fastboot::new(MockTransport::from_responses(&[b"FAILpartition not found"]));
        let error = fastboot
            .getvar("partition-size:boot", &NullReporter)
            .unwrap_err();
        assert!(error.to_string().contains("partition not found"));
    }

    #[test]
    fn download_sends_size_and_data() {
        let mut fastboot =
            Fastboot::new(MockTransport::from_responses(&[b"DATA00000004", b"OKAY"]));
        fastboot
            .download_bytes(&[0xde, 0xad, 0xbe, 0xef], &NullReporter)
            .expect("download");

        let written = fastboot.transport_mut().written();
        assert!(written.starts_with(b"download:00000004"));
        assert!(written.ends_with(&[0xde, 0xad, 0xbe, 0xef]));
    }

    #[test]
    fn closed_transport_is_reported() {
        let mut fastboot = Fastboot::new(MockTransport::new(vec![ReadStep::Closed]));
        let error = fastboot.getvar("version", &NullReporter).unwrap_err();
        assert!(error.to_string().contains("closed"));
    }

    #[test]
    fn timeout_is_reported() {
        let mut fastboot = Fastboot::new(MockTransport::new(vec![ReadStep::Timeout]));
        let error = fastboot.getvar("version", &NullReporter).unwrap_err();
        assert!(matches!(error, Error::Timeout(_)));
    }

    #[test]
    fn rejects_invalid_partition() {
        let mut fastboot = Fastboot::new(MockTransport::default());
        let error = fastboot.erase("boot; rm -rf /", &NullReporter).unwrap_err();
        assert!(error.to_string().contains("invalid partition"));
    }

    #[test]
    fn missing_max_download_size_is_not_fatal() {
        let mut fastboot = Fastboot::new(MockTransport::from_responses(&[b"FAILunknown variable"]));
        assert_eq!(fastboot.max_download_size(&NullReporter).unwrap(), None);
    }

    #[test]
    fn max_download_size_parses_hexadecimal() {
        let mut fastboot = Fastboot::new(MockTransport::from_responses(&[b"OKAY0x8000000"]));
        assert_eq!(
            fastboot.max_download_size(&NullReporter).unwrap(),
            Some(0x800_0000)
        );
    }

    #[test]
    fn rejects_commands_over_spec_limit() {
        let mut fastboot = Fastboot::new(MockTransport::default());
        let command = "x".repeat(65);
        let error = fastboot.command(&command, &NullReporter).unwrap_err();
        assert!(error.to_string().contains("maximum"));
    }
}
