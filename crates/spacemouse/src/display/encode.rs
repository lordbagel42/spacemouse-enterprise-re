use std::os::raw::{c_int, c_void};
use std::ptr;

use crate::display::{Framebuffer, PANEL_FB};
use crate::error::{Error, Result};

pub const HDR_LEN: usize = 512;

/// zlib's `Z_FIXED` strategy. Defined here rather than imported so the build does
/// not depend on which constants `libz-sys` chooses to re-export.
const Z_FIXED: c_int = 4;

/// `libz_sys::z_stream::zalloc`/`zfree` are plain (non-`Option`) `extern "C" fn`
/// pointers, so `std::mem::zeroed()` on the whole struct is undefined behavior —
/// a null function pointer is never a valid value of that type, and recent
/// rustc versions detect and abort on exactly this pattern. zlib itself treats
/// a zeroed `zalloc`/`zfree` as "use the default allocator", but Rust has no
/// portable way to express "the C library's default", so wire libc's allocator
/// through explicitly instead of ever materializing an invalid `z_stream`.
extern "C" fn zalloc(
    _opaque: *mut c_void,
    items: libz_sys::uInt,
    size: libz_sys::uInt,
) -> *mut c_void {
    unsafe { libc::calloc(items as libc::size_t, size as libc::size_t) as *mut c_void }
}

extern "C" fn zfree(_opaque: *mut c_void, address: *mut c_void) {
    unsafe { libc::free(address) }
}

/// Compress a framebuffer into the wire payload: raw DEFLATE data followed by the
/// 4-byte big-endian Adler-32 of the uncompressed input.
///
/// `windowBits = 15` produces a zlib stream; dropping the leading two bytes removes
/// its header while leaving the Adler-32 trailer intact, which is exactly what the
/// device expects.
pub fn encode_frame(fb: &Framebuffer) -> Result<Vec<u8>> {
    let input = fb.as_bytes();
    debug_assert_eq!(input.len(), PANEL_FB);

    unsafe {
        let mut s = libz_sys::z_stream {
            next_in: ptr::null_mut(),
            avail_in: 0,
            total_in: 0,
            next_out: ptr::null_mut(),
            avail_out: 0,
            total_out: 0,
            msg: ptr::null_mut(),
            state: ptr::null_mut(),
            zalloc,
            zfree,
            opaque: ptr::null_mut(),
            data_type: 0,
            adler: 0,
            reserved: 0,
        };
        let rc = libz_sys::deflateInit2_(
            &mut s,
            libz_sys::Z_DEFAULT_COMPRESSION,
            libz_sys::Z_DEFLATED,
            15,
            8,
            Z_FIXED,
            libz_sys::zlibVersion(),
            std::mem::size_of::<libz_sys::z_stream>() as c_int,
        );
        if rc != libz_sys::Z_OK {
            return Err(Error::Compress(rc));
        }

        let cap = libz_sys::deflateBound(&mut s, input.len() as libz_sys::uLong) as usize + 64;
        let mut out = vec![0u8; cap];

        s.next_in = input.as_ptr() as *mut u8;
        s.avail_in = input.len() as libz_sys::uInt;
        s.next_out = out.as_mut_ptr();
        s.avail_out = cap as libz_sys::uInt;

        let rc = libz_sys::deflate(&mut s, libz_sys::Z_FINISH);
        let total = s.total_out as usize;
        libz_sys::deflateEnd(&mut s);

        if rc != libz_sys::Z_STREAM_END {
            return Err(Error::Compress(rc));
        }
        out.truncate(total);
        out.drain(..2); // strip the 2-byte zlib header
        Ok(out)
    }
}

/// The 512-byte descriptor that precedes every payload.
///
/// `slide` sets bit 0x04, which plays a wipe-up transition. It must be set on the
/// first frame only — leaving it set replays the animation on every frame.
pub fn build_header(payload_len: u32, slide: bool) -> [u8; HDR_LEN] {
    let mut h = [0u8; HDR_LEN];
    h[0] = 0x11 | if slide { 0x04 } else { 0x00 };
    h[1] = 0x0f;
    h[2..6].copy_from_slice(&payload_len.to_le_bytes());
    // Constants inherited from the SpacePilot Pro's 320x240 panel. Byte-identical
    // across both devices, so not geometry — reproduce verbatim.
    h[11] = 0x3f;
    h[12] = 0x01;
    h[13] = 0xef;
    h[14] = 0x00;
    h[15] = 0x0f;
    h
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::display::Framebuffer;
    use flate2::read::DeflateDecoder;
    use std::io::Read;

    fn adler32(data: &[u8]) -> u32 {
        let (mut a, mut b) = (1u32, 0u32);
        for &x in data {
            a = (a + x as u32) % 65521;
            b = (b + a) % 65521;
        }
        (b << 16) | a
    }

    #[test]
    fn first_deflate_block_is_never_dynamic_huffman() {
        // The firmware implements only stored and fixed-Huffman blocks. A dynamic
        // block is discarded with no error, so this is the single most important
        // property of the encoder.
        let payload = encode_frame(&Framebuffer::new()).unwrap();
        let btype = (payload[0] >> 1) & 0b11;
        assert!(
            btype == 0 || btype == 1,
            "BTYPE={btype} would be silently discarded"
        );
    }

    #[test]
    fn payload_inflates_to_the_full_padded_framebuffer() {
        let payload = encode_frame(&Framebuffer::new()).unwrap();
        let mut out = Vec::new();
        DeflateDecoder::new(&payload[..])
            .read_to_end(&mut out)
            .unwrap();
        assert_eq!(out.len(), crate::display::PANEL_FB);
    }

    #[test]
    fn payload_ends_with_big_endian_adler32_of_the_framebuffer() {
        let fb = Framebuffer::new();
        let payload = encode_frame(&fb).unwrap();
        let split = payload.len() - 4;

        let mut out = Vec::new();
        DeflateDecoder::new(&payload[..split])
            .read_to_end(&mut out)
            .unwrap();
        assert_eq!(out.len(), crate::display::PANEL_FB);

        let trailer: [u8; 4] = payload[split..].try_into().unwrap();
        assert_eq!(u32::from_be_bytes(trailer), adler32(&out));
    }

    #[test]
    fn solid_black_encodes_to_exactly_1222_bytes() {
        // Golden value. Matches the C# reference implementation and the C tools in
        // linux/. If this moves, the encoder no longer matches the verified path.
        assert_eq!(encode_frame(&Framebuffer::new()).unwrap().len(), 1222);
    }

    #[test]
    fn header_sets_the_slide_bit_only_when_asked() {
        assert_eq!(build_header(1222, true)[0], 0x15);
        assert_eq!(build_header(1222, false)[0], 0x11);
    }

    #[test]
    fn header_matches_the_documented_layout() {
        let h = build_header(5855, false);
        assert_eq!(h.len(), 512);
        assert_eq!(h[1], 0x0f);
        assert_eq!(u32::from_le_bytes(h[2..6].try_into().unwrap()), 5855);
        assert_eq!(&h[6..11], &[0, 0, 0, 0, 0]);
        // Inherited 320x240 bounding box; reproduced verbatim, not our geometry.
        assert_eq!(&h[11..16], &[0x3f, 0x01, 0xef, 0x00, 0x0f]);
        assert!(h[16..].iter().all(|&b| b == 0));
    }
}
