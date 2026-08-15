use crate::error::Result;

/// Where a frame's bytes go. Implemented by the real bulk endpoint and by an
/// in-memory capture used to test the encoder without hardware.
pub trait Transport {
    /// Write every byte, or fail. Implementations must never return having written
    /// only part of the buffer — a truncated payload desyncs the device until it is
    /// physically re-enumerated.
    fn write_all(&mut self, buf: &[u8]) -> Result<()>;

    /// Re-establish the device from scratch, discarding whatever parser state it
    /// holds. On USB this is a port reset and re-enumeration — the only thing that
    /// recovers a panel desynced by a partial frame. Transports with nothing to
    /// re-enumerate keep the default and report success.
    fn reset(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Collects wire bytes in memory instead of sending them.
#[derive(Debug, Default)]
pub struct CaptureTransport {
    pub bytes: Vec<u8>,
}

impl CaptureTransport {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Transport for CaptureTransport {
    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        self.bytes.extend_from_slice(buf);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capture_transport_accumulates_every_write_in_order() {
        let mut t = CaptureTransport::new();
        t.write_all(&[1, 2, 3]).unwrap();
        t.write_all(&[4, 5]).unwrap();
        assert_eq!(t.bytes, vec![1, 2, 3, 4, 5]);
    }
}
