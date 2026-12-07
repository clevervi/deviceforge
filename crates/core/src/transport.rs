use crate::error::{Error, Result};

/// Bidirectional byte transport.
///
/// Protocol implementations are written against this trait so they can be
/// tested with in-memory transports and re-used over USB, TCP, or a future
/// transport without changing their wire logic.
pub trait ByteTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<()>;
    fn read(&mut self, buffer: &mut [u8]) -> Result<usize>;

    /// Reads exactly `buffer.len()` bytes or fails with a protocol error.
    fn read_exact(&mut self, mut buffer: &mut [u8]) -> Result<()> {
        while !buffer.is_empty() {
            let read = self.read(buffer)?;
            if read == 0 {
                return Err(Error::Protocol(
                    "transport closed before the expected bytes arrived".into(),
                ));
            }
            buffer = &mut buffer[read..];
        }
        Ok(())
    }
}
