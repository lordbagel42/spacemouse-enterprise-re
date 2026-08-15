use std::thread;
use std::time::{Duration, Instant};

use crate::display::{build_header, encode_frame, Framebuffer, Transport, HDR_LEN};
use crate::error::Result;

/// Conservative default. This is a full-speed device, and sustained bulk traffic can
/// starve interrupt endpoints of other devices sharing the same USB controller —
/// including, on a laptop, the keyboard. Budget by bytes rather than frames, because
/// payload size varies by two orders of magnitude with content.
pub const DEFAULT_RATE_LIMIT: u32 = 48 * 1024;

/// Owns the display endpoint. `send` takes `&mut self`, so the single-writer
/// requirement is a borrow-check error rather than a convention.
pub struct Display<T: Transport> {
    transport: T,
    sent_frame: bool,
    frames: u64,
    rate_limit: Option<u32>,
    next_due: Option<Instant>,
}

impl<T: Transport> Display<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            sent_frame: false,
            frames: 0,
            rate_limit: Some(DEFAULT_RATE_LIMIT),
            next_due: None,
        }
    }

    /// `None` removes the cap entirely.
    pub fn set_rate_limit(&mut self, bytes_per_sec: Option<u32>) {
        self.rate_limit = bytes_per_sec.filter(|&n| n > 0);
    }

    pub fn frames_sent(&self) -> u64 {
        self.frames
    }

    pub fn into_transport(self) -> T {
        self.transport
    }

    /// Encode and send one frame. The header and payload are written as one unit;
    /// there is deliberately no way for a caller to send only part of a frame.
    pub fn send(&mut self, fb: &Framebuffer) -> Result<()> {
        if let Some(due) = self.next_due {
            let now = Instant::now();
            if due > now {
                thread::sleep(due - now);
            }
        }

        let payload = encode_frame(fb)?;
        let header = build_header(payload.len() as u32, !self.sent_frame);

        self.transport.write_all(&header)?;
        self.transport.write_all(&payload)?;

        self.sent_frame = true;
        self.frames += 1;

        self.next_due = self.rate_limit.map(|bps| {
            let bytes = (HDR_LEN + payload.len()) as f64;
            Instant::now() + Duration::from_secs_f64(bytes / bps as f64)
        });
        Ok(())
    }

    /// Re-arm the slide-in transition, so the next frame wipes in. Used after a
    /// reconnect, where the panel has lost its contents.
    pub fn arm_transition(&mut self) {
        self.sent_frame = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{CaptureTransport, Framebuffer, HDR_LEN};

    fn frame_flags(bytes: &[u8]) -> Vec<u8> {
        // Walk header+payload pairs and collect byte 0 of each header.
        let mut flags = Vec::new();
        let mut off = 0;
        while off + HDR_LEN <= bytes.len() {
            flags.push(bytes[off]);
            let len = u32::from_le_bytes(bytes[off + 2..off + 6].try_into().unwrap()) as usize;
            off += HDR_LEN + len;
        }
        flags
    }

    #[test]
    fn slide_bit_is_set_on_the_first_frame_only() {
        let mut d = Display::new(CaptureTransport::new());
        d.set_rate_limit(None);
        let fb = Framebuffer::new();
        d.send(&fb).unwrap();
        d.send(&fb).unwrap();
        d.send(&fb).unwrap();
        assert_eq!(
            frame_flags(&d.into_transport().bytes),
            vec![0x15, 0x11, 0x11]
        );
    }

    #[test]
    fn each_frame_is_a_header_then_exactly_the_declared_payload() {
        let mut d = Display::new(CaptureTransport::new());
        d.set_rate_limit(None);
        d.send(&Framebuffer::new()).unwrap();

        let bytes = d.into_transport().bytes;
        let declared = u32::from_le_bytes(bytes[2..6].try_into().unwrap()) as usize;
        assert_eq!(bytes.len(), HDR_LEN + declared);
    }

    #[test]
    fn counts_frames_sent() {
        let mut d = Display::new(CaptureTransport::new());
        d.set_rate_limit(None);
        assert_eq!(d.frames_sent(), 0);
        d.send(&Framebuffer::new()).unwrap();
        assert_eq!(d.frames_sent(), 1);
    }
}
