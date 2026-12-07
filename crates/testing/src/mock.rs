use std::collections::VecDeque;

use deviceforge_core::{ByteTransport, Error, Result};

/// One scripted read result.
#[derive(Debug, Clone)]
pub enum ReadStep {
    Data(Vec<u8>),
    Timeout,
    Closed,
    Error(String),
}

/// Deterministic in-memory transport for protocol tests.
#[derive(Debug, Default)]
pub struct MockTransport {
    steps: VecDeque<ReadStep>,
    written: Vec<u8>,
}

impl MockTransport {
    #[must_use]
    pub fn new(steps: Vec<ReadStep>) -> Self {
        Self {
            steps: steps.into(),
            written: Vec::new(),
        }
    }

    #[must_use]
    pub fn from_responses(responses: &[&[u8]]) -> Self {
        Self::new(
            responses
                .iter()
                .map(|response| ReadStep::Data(response.to_vec()))
                .collect(),
        )
    }

    pub fn push(&mut self, step: ReadStep) {
        self.steps.push_back(step);
    }

    #[must_use]
    pub fn written(&self) -> &[u8] {
        &self.written
    }

    pub fn take_written(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.written)
    }

    #[must_use]
    pub fn remaining_steps(&self) -> usize {
        self.steps.len()
    }
}

impl ByteTransport for MockTransport {
    fn write_all(&mut self, data: &[u8]) -> Result<()> {
        self.written.extend_from_slice(data);
        Ok(())
    }

    fn read(&mut self, buffer: &mut [u8]) -> Result<usize> {
        let Some(step) = self.steps.pop_front() else {
            return Err(Error::Protocol(
                "MockTransport has no scripted read remaining".into(),
            ));
        };

        match step {
            ReadStep::Data(data) => {
                if data.len() > buffer.len() {
                    let remainder = data[buffer.len()..].to_vec();
                    buffer.copy_from_slice(&data[..buffer.len()]);
                    self.steps.push_front(ReadStep::Data(remainder));
                    Ok(buffer.len())
                } else {
                    buffer[..data.len()].copy_from_slice(&data);
                    Ok(data.len())
                }
            }
            ReadStep::Timeout => Err(Error::Timeout("scripted timeout".into())),
            ReadStep::Closed => Ok(0),
            ReadStep::Error(message) => Err(Error::Transport(message)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_writes_and_replays_data() {
        let mut transport = MockTransport::from_responses(&[b"OKAY"]);
        transport.write_all(b"hello").unwrap();
        let mut buffer = [0u8; 8];
        let read = transport.read(&mut buffer).unwrap();
        assert_eq!(&buffer[..read], b"OKAY");
        assert_eq!(transport.written(), b"hello");
    }
}
