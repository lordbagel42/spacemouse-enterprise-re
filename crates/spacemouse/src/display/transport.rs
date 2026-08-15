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

use std::time::Duration;

use crate::error::Error;

pub const VID: u16 = 0x256f;
pub const PID: u16 = 0xc633;
/// Vendor-specific interface. No kernel driver, no alternate setting, no handshake.
pub const IFACE_DISPLAY: u8 = 0;
pub const EP_DISPLAY: u8 = 0x01;

const WRITE_TIMEOUT: Duration = Duration::from_secs(3);
const MAX_STALLS: u32 = 5;

pub struct UsbTransport {
    handle: rusb::DeviceHandle<rusb::GlobalContext>,
}

impl UsbTransport {
    pub fn open() -> Result<Self> {
        let handle = rusb::open_device_with_vid_pid(VID, PID).ok_or(Error::DeviceNotFound)?;
        // Harmless if no driver is bound, which is the normal case for interface 0.
        let _ = handle.set_auto_detach_kernel_driver(true);
        handle
            .claim_interface(IFACE_DISPLAY)
            .map_err(|e| Error::Usb(format!("claim interface {IFACE_DISPLAY}: {e}")))?;
        Ok(Self { handle })
    }
}

impl Transport for UsbTransport {
    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        let mut off = 0;
        let mut stalls = 0;
        while off < buf.len() {
            match self
                .handle
                .write_bulk(EP_DISPLAY, &buf[off..], WRITE_TIMEOUT)
            {
                Ok(0) => {
                    stalls += 1;
                    if stalls > MAX_STALLS {
                        return Err(Error::Usb(format!(
                            "stalled at {off}/{} bytes; the panel is probably desynced",
                            buf.len()
                        )));
                    }
                }
                Ok(n) => {
                    off += n;
                    stalls = 0;
                }
                // A timeout may still have moved bytes. Resuming from where it stopped
                // is the correct recovery; restarting or abandoning would desync it.
                Err(rusb::Error::Timeout) => {
                    stalls += 1;
                    if stalls > MAX_STALLS {
                        return Err(Error::Usb(format!("timed out at {off}/{}", buf.len())));
                    }
                }
                Err(e) => return Err(Error::Usb(format!("bulk write at {off}: {e}"))),
            }
        }
        Ok(())
    }

    /// Triggers a USB port reset and re-enumeration, which is the only thing that
    /// recovers a desynced panel.
    fn reset(&mut self) -> Result<()> {
        self.handle
            .reset()
            .map_err(|e| Error::Usb(format!("reset: {e}")))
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

    #[test]
    fn device_constants_match_the_protocol_reference() {
        assert_eq!(VID, 0x256f);
        assert_eq!(PID, 0xc633);
        assert_eq!(IFACE_DISPLAY, 0);
        assert_eq!(EP_DISPLAY, 0x01);
    }

    #[test]
    #[ignore = "requires the device"]
    fn usb_transport_opens_and_sends_one_frame() {
        use crate::display::{Display, Framebuffer};
        let mut d = Display::new(UsbTransport::open().unwrap());
        let mut fb = Framebuffer::new();
        for x in 0..640u16 {
            for y in 0..150u16 {
                fb.put_px(x, y, 0, 40, 80);
            }
        }
        d.send(&fb).unwrap();
    }
}
