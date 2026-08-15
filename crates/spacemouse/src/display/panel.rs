use std::thread;
use std::time::{Duration, Instant};

use crate::display::{build_header, encode_frame, Framebuffer, Transport, HDR_LEN};
use crate::error::{Error, Result};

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
    /// Set when a `send()` fails after the wire write was attempted. A failed
    /// bulk transfer can leave the device holding a partial frame with no way
    /// for the host to undo it, so once poisoned every subsequent `send()` is
    /// refused until `reset()` acknowledges the device has been re-enumerated.
    poisoned: bool,
}

impl<T: Transport> Display<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            sent_frame: false,
            frames: 0,
            rate_limit: Some(DEFAULT_RATE_LIMIT),
            next_due: None,
            poisoned: false,
        }
    }

    /// `None` removes the cap entirely, including any deadline already pending
    /// from a previous frame.
    pub fn set_rate_limit(&mut self, bytes_per_sec: Option<u32>) {
        self.rate_limit = bytes_per_sec.filter(|&n| n > 0);
        if self.rate_limit.is_none() {
            self.next_due = None;
        }
    }

    pub fn frames_sent(&self) -> u64 {
        self.frames
    }

    pub fn into_transport(self) -> T {
        self.transport
    }

    /// Encode and send one frame. The header and payload are written as a single
    /// `Transport::write_all` call over one contiguous buffer, so there is no
    /// point between them where a caller-visible partial frame could occur at
    /// this API's level: it's one call, and it either goes out whole or fails
    /// whole.
    ///
    /// That still leaves a real failure mode below this API: `write_all` itself
    /// can fail partway through a large in-flight USB transfer, and once bytes
    /// are on the wire nothing on the host can retract them. If that happens,
    /// `send` poisons this `Display` — every call after a failure returns
    /// [`Error::Desynced`] without touching the transport again, rather than
    /// risking a second, differently-tagged header landing on top of a device
    /// that may already be out of sync. Call [`Display::reset`] once the device
    /// has been re-enumerated to clear the poison and resume sending.
    pub fn send(&mut self, fb: &Framebuffer) -> Result<()> {
        if self.poisoned {
            return Err(Error::Desynced);
        }

        if let Some(due) = self.next_due {
            let now = Instant::now();
            if due > now {
                thread::sleep(due - now);
            }
        }

        let payload = encode_frame(fb)?;
        let header = build_header(payload.len() as u32, !self.sent_frame);

        let mut frame = Vec::with_capacity(HDR_LEN + payload.len());
        frame.extend_from_slice(&header);
        frame.extend_from_slice(&payload);

        if let Err(err) = self.transport.write_all(&frame) {
            self.poisoned = true;
            return Err(err);
        }

        self.sent_frame = true;
        self.frames += 1;

        self.next_due = self
            .rate_limit
            .map(|bps| Instant::now() + Duration::from_secs_f64(frame.len() as f64 / bps as f64));
        Ok(())
    }

    /// Re-arm the slide-in transition, so the next frame wipes in. Used after a
    /// reconnect, where the panel has lost its contents.
    pub fn arm_transition(&mut self) {
        self.sent_frame = false;
    }

    /// Clear the poisoned state left by a failed `send()`. Call this only after
    /// the device has actually been re-enumerated (physically replugged, or the
    /// transport otherwise knows it is talking to a fresh device) — the poison
    /// exists precisely because the host can't verify that on its own. Also
    /// re-arms the slide-in transition, since a re-enumerated device has lost
    /// whatever was on the panel and should wipe back in.
    pub fn reset(&mut self) {
        self.poisoned = false;
        self.arm_transition();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::{CaptureTransport, Framebuffer, HDR_LEN};

    /// Test-only transport that counts calls to `write_all` and can be told to
    /// fail on a specific (1-indexed) call, to exercise the partial-write and
    /// poisoning paths that `CaptureTransport` (which always succeeds) cannot.
    struct FlakyTransport {
        calls: u32,
        fail_on: Option<u32>,
    }

    impl FlakyTransport {
        fn new() -> Self {
            Self {
                calls: 0,
                fail_on: None,
            }
        }

        fn failing_on(call: u32) -> Self {
            Self {
                calls: 0,
                fail_on: Some(call),
            }
        }
    }

    impl Transport for FlakyTransport {
        fn write_all(&mut self, _buf: &[u8]) -> Result<()> {
            self.calls += 1;
            if self.fail_on == Some(self.calls) {
                return Err(Error::Usb("simulated failure".into()));
            }
            Ok(())
        }
    }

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

    #[test]
    fn a_frame_is_delivered_as_exactly_one_write_all_call() {
        let mut d = Display::new(FlakyTransport::new());
        d.set_rate_limit(None);
        d.send(&Framebuffer::new()).unwrap();
        assert_eq!(d.into_transport().calls, 1);
    }

    #[test]
    fn a_failed_send_poisons_the_display_and_blocks_further_writes() {
        let mut d = Display::new(FlakyTransport::failing_on(1));
        d.set_rate_limit(None);

        let first = d.send(&Framebuffer::new()).unwrap_err();
        assert!(matches!(first, Error::Usb(_)));

        let second = d.send(&Framebuffer::new()).unwrap_err();
        assert!(matches!(second, Error::Desynced));

        // The poisoned send must not have touched the transport again.
        assert_eq!(d.into_transport().calls, 1);
    }

    #[test]
    fn reset_clears_the_poison_and_allows_sending_again() {
        let mut d = Display::new(FlakyTransport::failing_on(1));
        d.set_rate_limit(None);

        d.send(&Framebuffer::new()).unwrap_err();
        d.reset();
        d.send(&Framebuffer::new()).unwrap();

        assert_eq!(d.frames_sent(), 1);
    }

    #[test]
    fn set_rate_limit_none_clears_a_pending_deadline() {
        let mut d = Display::new(CaptureTransport::new());
        // A frame is ~1734 bytes (512 header + 1222 payload for a blank
        // framebuffer); at 1000 bytes/sec that leaves a deadline over a
        // second out. Disabling the limit must clear it, not just stop
        // scheduling new ones.
        d.set_rate_limit(Some(1_000));
        d.send(&Framebuffer::new()).unwrap();

        d.set_rate_limit(None);

        let start = Instant::now();
        d.send(&Framebuffer::new()).unwrap();
        assert!(start.elapsed() < Duration::from_millis(500));
    }
}
