use crate::error::{Error, Result};

pub const PANEL_W: usize = 640;
pub const PANEL_H: usize = 150;
pub const PANEL_STRIDE: usize = PANEL_W * 2;
/// Bytes actually shown on the panel.
pub const PANEL_PIXELS: usize = PANEL_STRIDE * PANEL_H;
/// Bytes handed to the compressor. 0x2F000 — the protocol reference's `0x2EE00`
/// is wrong arithmetic; the decimal 192512 is what the working driver uses.
pub const PANEL_FB: usize = 192_512;

const RGB24_LEN: usize = PANEL_W * PANEL_H * 3;

/// A 640×150 BGR565 framebuffer padded to the length the device expects.
pub struct Framebuffer {
    buf: Box<[u8]>,
}

impl Framebuffer {
    pub fn new() -> Self {
        Self {
            buf: vec![0u8; PANEL_FB].into_boxed_slice(),
        }
    }

    /// Blue occupies the high bits. A coordinate outside the panel is ignored: the
    /// write is dropped entirely, not clamped into range and not wrapped.
    pub fn put_px(&mut self, x: u16, y: u16, r: u8, g: u8, b: u8) {
        let (x, y) = (x as usize, y as usize);
        if x >= PANEL_W || y >= PANEL_H {
            return;
        }
        let px: u16 = (((b as u16) >> 3) << 11) | (((g as u16) >> 2) << 5) | ((r as u16) >> 3);
        let o = y * PANEL_STRIDE + x * 2;
        self.buf[o] = (px & 0xFF) as u8;
        self.buf[o + 1] = (px >> 8) as u8;
    }

    pub fn from_rgb24(&mut self, rgb: &[u8]) -> Result<()> {
        if rgb.len() != RGB24_LEN {
            return Err(Error::FrameSize {
                expected: RGB24_LEN,
                got: rgb.len(),
            });
        }
        for y in 0..PANEL_H {
            for x in 0..PANEL_W {
                let i = (y * PANEL_W + x) * 3;
                self.put_px(x as u16, y as u16, rgb[i], rgb[i + 1], rgb[i + 2]);
            }
        }
        Ok(())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.buf
    }
}

impl Default for Framebuffer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn framebuffer_is_the_padded_length_not_the_pixel_length() {
        // 0x2F000, not 0x2EE00. The trailing 512 bytes are compressed but not displayed.
        assert_eq!(Framebuffer::new().as_bytes().len(), 192_512);
        assert_eq!(PANEL_PIXELS, 192_000);
    }

    #[test]
    fn new_framebuffer_is_all_zero() {
        assert!(Framebuffer::new().as_bytes().iter().all(|&b| b == 0));
    }

    #[test]
    fn packs_bgr565_with_blue_in_the_high_bits() {
        let mut fb = Framebuffer::new();

        fb.put_px(0, 0, 255, 0, 0);
        assert_eq!(&fb.as_bytes()[0..2], &[0x1F, 0x00], "red -> 0x001F");

        fb.put_px(1, 0, 0, 255, 0);
        assert_eq!(&fb.as_bytes()[2..4], &[0xE0, 0x07], "green -> 0x07E0");

        fb.put_px(2, 0, 0, 0, 255);
        assert_eq!(&fb.as_bytes()[4..6], &[0x00, 0xF8], "blue -> 0xF800");
    }

    #[test]
    fn row_stride_is_1280_bytes() {
        let mut fb = Framebuffer::new();
        fb.put_px(0, 1, 255, 0, 0);
        assert_eq!(&fb.as_bytes()[1280..1282], &[0x1F, 0x00]);
    }

    #[test]
    fn put_px_outside_the_panel_is_ignored() {
        let mut fb = Framebuffer::new();
        fb.put_px(640, 0, 255, 255, 255);
        fb.put_px(0, 150, 255, 255, 255);
        assert!(fb.as_bytes().iter().all(|&b| b == 0));
    }

    #[test]
    fn from_rgb24_rejects_a_wrong_sized_buffer() {
        let mut fb = Framebuffer::new();
        let err = fb.from_rgb24(&[0u8; 10]).unwrap_err();
        assert!(matches!(
            err,
            Error::FrameSize {
                expected: 288_000,
                got: 10
            }
        ));
    }

    #[test]
    fn from_rgb24_converts_every_pixel() {
        let mut rgb = vec![0u8; PANEL_W * PANEL_H * 3];
        rgb[0] = 255; // first pixel red
        let last = (PANEL_W * PANEL_H - 1) * 3;
        rgb[last + 2] = 255; // last pixel blue

        let mut fb = Framebuffer::new();
        fb.from_rgb24(&rgb).unwrap();

        assert_eq!(&fb.as_bytes()[0..2], &[0x1F, 0x00]);
        let o = (PANEL_H - 1) * PANEL_STRIDE + (PANEL_W - 1) * 2;
        assert_eq!(&fb.as_bytes()[o..o + 2], &[0x00, 0xF8]);
        // padding after the pixel data must stay zero
        assert!(fb.as_bytes()[PANEL_PIXELS..].iter().all(|&b| b == 0));
    }
}
