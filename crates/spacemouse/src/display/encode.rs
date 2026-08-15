use std::os::raw::{c_int, c_void};
use std::ptr;

use crate::display::{Framebuffer, PANEL_FB};
use crate::error::{Error, Result};

pub const HDR_LEN: usize = 512;

// `Display::send` concatenates the header and the payload into a single
// `Transport::write_all` call (one bulk transfer) instead of writing them
// separately. That is only wire-identical to two separate transfers because
// `HDR_LEN` is an exact multiple of the 64-byte full-speed USB max packet size,
// so concatenating them cannot shift any packet boundary or move a short-packet
// terminator. This assertion makes that precondition a build-time fact instead
// of something only this comment remembers.
const _: () = assert!(
    HDR_LEN % 64 == 0,
    "concatenating header+payload into one bulk transfer only preserves the packet sequence \
     because the header is an exact multiple of the 64-byte full-speed max packet size"
);

/// zlib's `Z_FIXED` strategy. Defined here rather than imported so the build does
/// not depend on which constants `libz-sys` chooses to re-export.
const Z_FIXED: c_int = 4;

/// SAFETY: zlib calls this only through the `zalloc` field of a `z_stream` it is
/// initializing, always with `items * size` describing the block it wants, and
/// it checks for a null return (mapping it to `Z_MEM_ERROR`) rather than assuming
/// success. `calloc` either returns null or a pointer valid and zeroed for
/// `items * size` bytes, which is exactly the contract zlib expects here.
extern "C" fn zalloc(
    _opaque: *mut c_void,
    items: libz_sys::uInt,
    size: libz_sys::uInt,
) -> *mut c_void {
    unsafe { libc::calloc(items as libc::size_t, size as libc::size_t) as *mut c_void }
}

/// SAFETY: zlib calls this only through the `zfree` field of the same `z_stream`
/// whose `zalloc` field is the function above, and only ever passes back a
/// pointer that `zalloc` itself returned (zlib's own contract — it never frees a
/// pointer it did not obtain through this pair, and never frees the same one
/// twice). So every pointer reaching this function is exactly what `calloc`
/// allocated, and `free` is the matched deallocator for it: both go through
/// `libc`, i.e. this process's single C runtime, so there is no cross-allocator
/// mismatch.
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

    // `z_stream::zalloc`/`zfree` are plain (non-`Option`) `extern "C" fn` pointers,
    // so `std::mem::zeroed()` on the whole struct is undefined behavior — a null
    // function pointer is never a valid value of that type, and recent rustc
    // versions detect and abort the process on exactly this pattern
    // (`invalid_value` is warn-by-default, so the equivalent code also fails this
    // crate's `-D warnings` gate at compile time, before a test would ever catch
    // it at runtime). zlib itself treats a zeroed zalloc/zfree as "use the
    // default allocator", but Rust has no portable way to express "the C
    // library's default", so every field below is given an explicit, valid value
    // instead: the pointer/length pairs zlib has not yet had a chance to set are
    // null/zero (which is what `deflateInit2_` expects from a stream it is about
    // to initialize), and `zalloc`/`zfree` point at the real functions above
    // rather than at an invalid all-zero pointer.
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

    // SAFETY: `s` is the fully and validly initialized `z_stream` constructed
    // just above (every field given an explicit value, none left as an invalid
    // zeroed function pointer). `zlibVersion()` returns a pointer to a
    // NUL-terminated static string zlib owns for the life of the process, and
    // `size_of::<z_stream>()` is the exact size the `libz-sys` bindings were
    // generated against — the ABI check `deflateInit2_` performs before touching
    // any other field, to reject a header/library size mismatch.
    let rc = unsafe {
        libz_sys::deflateInit2_(
            &mut s,
            libz_sys::Z_DEFAULT_COMPRESSION,
            libz_sys::Z_DEFLATED,
            15,
            8,
            Z_FIXED,
            libz_sys::zlibVersion(),
            std::mem::size_of::<libz_sys::z_stream>() as c_int,
        )
    };
    if rc != libz_sys::Z_OK {
        return Err(Error::Compress(rc));
    }

    // SAFETY: `s` was just successfully initialized by `deflateInit2_` above and
    // has not been touched since; `deflateBound` only reads `s` to consult the
    // compression parameters already installed in it.
    let cap =
        unsafe { libz_sys::deflateBound(&mut s, input.len() as libz_sys::uLong) } as usize + 64;
    let mut out = vec![0u8; cap];

    // Casting away constness here is benign, not a hazard glossed over: zlib's
    // `deflate` only ever *reads* through `next_in` — up to `avail_in` bytes,
    // advancing `next_in`/`avail_in` itself as it consumes input — and never
    // writes through the pointee. `input` borrows from `fb`, which the caller
    // keeps alive for at least this call, so the pointee stays valid throughout.
    // `out` is sized to `deflateBound(..) + 64`, which zlib guarantees is enough
    // to fully drain `avail_in` bytes in one `Z_FINISH` call, so `next_out`/
    // `avail_out` cannot run out either. Setting these fields is an ordinary safe
    // struct-field write; it is the `deflate` call below that relies on the
    // pointers being valid for the extents just described.
    s.next_in = input.as_ptr() as *mut u8;
    s.avail_in = input.len() as libz_sys::uInt;
    s.next_out = out.as_mut_ptr();
    s.avail_out = cap as libz_sys::uInt;

    // SAFETY: `s` is initialized (see above) and its `next_in`/`avail_in`/
    // `next_out`/`avail_out` fields were just set to point at buffers valid for
    // the extents recorded in those same fields, per the comment above.
    let rc = unsafe { libz_sys::deflate(&mut s, libz_sys::Z_FINISH) };
    let total = s.total_out as usize;
    // SAFETY: this `deflateEnd` call is reached on every path out of this
    // function from here on — both the success path below and the
    // `Err(Error::Compress(rc))` path a few lines down run after it, never
    // before it — so the internal state `deflateInit2_` allocated (via `zalloc`
    // above) is always released exactly once, never leaked and never freed
    // twice.
    unsafe { libz_sys::deflateEnd(&mut s) };

    if rc != libz_sys::Z_STREAM_END {
        return Err(Error::Compress(rc));
    }
    out.truncate(total);
    out.drain(..2); // strip the 2-byte zlib header
    Ok(out)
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
    fn realistic_panel_frame_is_still_never_dynamic_huffman() {
        // Every test above compresses an all-zero framebuffer, which is the one
        // input where even a general-purpose deflate implementation is likely to
        // pick a stored or fixed-Huffman block on its own — so none of them can
        // actually demonstrate that Z_FIXED is the thing forcing that choice.
        //
        // This test instead compresses realistic, non-trivial panel content: a
        // per-channel row/column gradient with a low-amplitude (3-bit) PRNG
        // jitter mixed into each channel. That content is compressible — nowhere
        // near uniformly random — but not so regular that it degenerates to long
        // runs of identical bytes either, so it is exactly the kind of data on
        // which a general-purpose deflate strategy WOULD choose a
        // dynamic-Huffman block: measured, `Z_DEFAULT_STRATEGY` picks BTYPE=2 on
        // this generator's output. That is what makes this test able to fail —
        // and therefore what makes it able to prove `Z_FIXED` is doing anything.
        //
        // Uniformly random bytes, used by an earlier version of this test,
        // cannot serve this purpose: being incompressible, they deflate to a
        // stored block (BTYPE=0) under every strategy, so a test built on them
        // passes unconditionally regardless of which strategy `encode_frame`
        // actually uses.
        //
        // The jitter comes from a small deterministic xorshift32 PRNG (fixed
        // seed, no external dependency), so the input, and therefore this test,
        // is exactly reproducible.
        let mut state: u32 = 0x1234_5678;
        let mut next_u32 = move || {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state
        };

        let w = crate::display::PANEL_W;
        let h = crate::display::PANEL_H;
        let mut rgb = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let i = (y * w + x) * 3;
                let r = (x * 255 / w) as i32;
                let g = (y * 255 / h) as i32;
                let b = ((x + y) * 255 / (w + h)) as i32;
                // 3-bit jitter, i.e. roughly -4..=3.
                let jr = (next_u32() & 0x7) as i32 - 4;
                let jg = (next_u32() & 0x7) as i32 - 4;
                let jb = (next_u32() & 0x7) as i32 - 4;
                rgb[i] = (r + jr).clamp(0, 255) as u8;
                rgb[i + 1] = (g + jg).clamp(0, 255) as u8;
                rgb[i + 2] = (b + jb).clamp(0, 255) as u8;
            }
        }

        let mut fb = Framebuffer::new();
        fb.from_rgb24(&rgb).unwrap();
        let payload = encode_frame(&fb).unwrap();

        let btype = (payload[0] >> 1) & 0b11;
        assert!(
            btype == 0 || btype == 1,
            "BTYPE={btype} would be silently discarded on realistic panel content"
        );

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
