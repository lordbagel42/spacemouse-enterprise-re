# SpaceMouse Core Crate Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Rust crate `spacemouse` that drives the SpaceMouse Enterprise's 640×150 LCD, decodes its motion and button reports, and configures the device — replacing the C tools in `linux/`.

**Architecture:** A library with two hardware-facing traits (`Transport` for the display's USB bulk endpoint, `HidTransport` for hidraw) so every layer above them is testable with no device attached. The display path is framebuffer → `Z_FIXED` deflate → 512-byte header → two bulk writes. The input path is hidraw reads → a stateful `Decoder` that diffs button masks. Unidentified device registers live behind a non-default cargo feature.

**Tech Stack:** Rust 2021, `libz-sys` (raw zlib FFI, needed for `Z_FIXED`), `rusb` (libusb), `libc` (hidraw ioctls), `clap` (CLI), `thiserror`. Dev-only: `flate2` for decompression in tests.

**Spec:** `docs/superpowers/specs/2026-08-14-spacemouse-sdk-design.md`

## Global Constraints

- **Framebuffer length is exactly 192512 bytes (`0x2F000`).** Not `0x2EE00`, which is 192000. Only the first 192000 are displayed; the trailing 512 must be zero.
- **Deflate MUST use `Z_FIXED`.** The firmware implements only stored and fixed-Huffman blocks. A dynamic-Huffman frame is discarded silently — no error, no stall, the image simply never appears.
- **The 2-byte zlib header is stripped**; the 4-byte big-endian Adler-32 trailer is kept.
- **Header byte 0 is `0x15` on the first frame only, `0x11` thereafter.** Leaving bit `0x04` set replays a wipe animation on every frame.
- **No public API may write a partial frame.** Header and payload are one atomic unit — a payload abandoned part-way desyncs the device until re-enumeration.
- **`Drop` must never abort a transfer in flight.** Signal handling belongs in binaries, never the library.
- **Pixel format is BGR565** — blue in the high bits. Row stride 1280 bytes.
- **Reports `0x05`, `0x07`, `0x0B`, `0x19` have no safe-API *method* that reaches them without
  the `raw-reports` feature and a `RiskAcknowledged` token.** This is an intent barrier on the
  high-level `Config` type, not a capability boundary: it does not and cannot (short of making
  `HidTransport` or its methods non-public — sealing the trait would not do it, since both the
  trait and `HidRawDevice` are `pub`) stop a caller holding a raw `HidTransport` implementor —
  e.g. `HidRawDevice` — from writing any report ID directly, on default features, with no token.
  The gate exists to make the dangerous path deliberate and greppable, not to make it impossible.
- Crate lives at `crates/spacemouse/` under a workspace root `Cargo.toml`.
- Every task ends with `cargo test` passing and `cargo clippy -- -D warnings` clean.

---

### Task 1: Workspace, crate skeleton, and `Framebuffer`

**Files:**
- Create: `Cargo.toml` (workspace root)
- Create: `crates/spacemouse/Cargo.toml`
- Create: `crates/spacemouse/src/lib.rs`
- Create: `crates/spacemouse/src/error.rs`
- Create: `crates/spacemouse/src/display/mod.rs`
- Create: `crates/spacemouse/src/display/framebuffer.rs`

**Interfaces:**
- Consumes: nothing
- Produces: `PANEL_W: usize = 640`, `PANEL_H: usize = 150`, `PANEL_STRIDE: usize = 1280`, `PANEL_PIXELS: usize = 192_000`, `PANEL_FB: usize = 192_512`; `Framebuffer::new() -> Framebuffer`, `Framebuffer::put_px(&mut self, x: u16, y: u16, r: u8, g: u8, b: u8)`, `Framebuffer::from_rgb24(&mut self, rgb: &[u8]) -> Result<(), Error>`, `Framebuffer::as_bytes(&self) -> &[u8]`; `Error` enum with variants `FrameSize { expected: usize, got: usize }`, `Compress(i32)`, `Usb(String)`, `Hid(std::io::Error)`, `DeviceNotFound`, `Range { what: &'static str, got: u32, max: u32 }`.

- [ ] **Step 1: Create the workspace root**

Create `Cargo.toml` at the repository root:

```toml
[workspace]
resolver = "2"
members = ["crates/spacemouse"]

[workspace.package]
edition = "2021"
license = "MIT"
```

- [ ] **Step 2: Create the crate manifest**

Create `crates/spacemouse/Cargo.toml`:

```toml
[package]
name = "spacemouse"
version = "0.1.0"
edition.workspace = true
license.workspace = true
description = "Driver for the 3Dconnexion SpaceMouse Enterprise: LCD, motion, buttons, configuration"

[dependencies]
libz-sys = "1.1"
libc = "0.2"
rusb = "0.9"
thiserror = "2"

[dev-dependencies]
flate2 = "1"

[features]
default = []
raw-reports = []
```

- [ ] **Step 3: Write the failing tests for `Framebuffer`**

Create `crates/spacemouse/src/display/framebuffer.rs` containing only this test module for now:

```rust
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
        assert!(matches!(err, Error::FrameSize { expected: 288_000, got: 10 }));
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
```

- [ ] **Step 4: Run the tests to verify they fail**

Run: `cargo test -p spacemouse`
Expected: FAIL — `cannot find type Framebuffer in this scope`.

- [ ] **Step 5: Write `error.rs`**

Create `crates/spacemouse/src/error.rs`:

```rust
use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("frame buffer must be {expected} bytes, got {got}")]
    FrameSize { expected: usize, got: usize },

    #[error("zlib deflate failed with code {0}")]
    Compress(i32),

    #[error("usb error: {0}")]
    Usb(String),

    #[error("hid error: {0}")]
    Hid(#[from] std::io::Error),

    #[error("SpaceMouse Enterprise (256f:c633) not found, or no permission to open it")]
    DeviceNotFound,

    #[error("{what} must be 0..={max}, got {got}")]
    Range { what: &'static str, got: u32, max: u32 },
}
```

- [ ] **Step 6: Implement `Framebuffer`**

Prepend to `crates/spacemouse/src/display/framebuffer.rs` (above the test module):

```rust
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
        Self { buf: vec![0u8; PANEL_FB].into_boxed_slice() }
    }

    /// Blue occupies the high bits. Coordinates outside the panel are dropped,
    /// matching the reference driver, which clamps rather than wraps.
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
            return Err(Error::FrameSize { expected: RGB24_LEN, got: rgb.len() });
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
```

- [ ] **Step 7: Wire up the modules**

Create `crates/spacemouse/src/display/mod.rs`:

```rust
pub mod framebuffer;

pub use framebuffer::{Framebuffer, PANEL_FB, PANEL_H, PANEL_PIXELS, PANEL_STRIDE, PANEL_W};
```

Create `crates/spacemouse/src/lib.rs`:

```rust
//! Driver for the 3Dconnexion SpaceMouse Enterprise (`256f:c633`).
//!
//! Protocol reference: `SpaceMouse-Enterprise-Protocol.md` in the repository root.

pub mod display;
pub mod error;

pub use display::{Framebuffer, PANEL_FB, PANEL_H, PANEL_W};
pub use error::{Error, Result};
```

- [ ] **Step 8: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 7 tests.

Run: `cargo clippy -p spacemouse -- -D warnings`
Expected: no warnings.

- [ ] **Step 9: Commit**

```bash
git add Cargo.toml crates/spacemouse
git commit -m "feat(spacemouse): framebuffer with BGR565 packing"
```

---

### Task 2: `Z_FIXED` encoder and frame header

**Files:**
- Create: `crates/spacemouse/src/display/encode.rs`
- Modify: `crates/spacemouse/src/display/mod.rs`

**Interfaces:**
- Consumes: `Framebuffer`, `PANEL_FB`, `Error`, `Result` from Task 1
- Produces: `encode_frame(fb: &Framebuffer) -> Result<Vec<u8>>` returning the wire payload (raw deflate + big-endian Adler-32, zlib header stripped); `build_header(payload_len: u32, slide: bool) -> [u8; 512]`; `HDR_LEN: usize = 512`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/display/encode.rs` containing only this test module:

```rust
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
        assert!(btype == 0 || btype == 1, "BTYPE={btype} would be silently discarded");
    }

    #[test]
    fn payload_inflates_to_the_full_padded_framebuffer() {
        let payload = encode_frame(&Framebuffer::new()).unwrap();
        let mut out = Vec::new();
        DeflateDecoder::new(&payload[..]).read_to_end(&mut out).unwrap();
        assert_eq!(out.len(), crate::display::PANEL_FB);
    }

    #[test]
    fn payload_ends_with_big_endian_adler32_of_the_framebuffer() {
        let fb = Framebuffer::new();
        let payload = encode_frame(&fb).unwrap();

        let mut dec = DeflateDecoder::new(&payload[..]);
        let mut out = Vec::new();
        dec.read_to_end(&mut out).unwrap();

        let consumed = dec.total_in() as usize;
        let trailer = &payload[consumed..];
        assert_eq!(trailer.len(), 4, "expected a 4-byte Adler-32 trailer");
        assert_eq!(u32::from_be_bytes(trailer.try_into().unwrap()), adler32(&out));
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
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse encode`
Expected: FAIL — `cannot find function encode_frame`.

- [ ] **Step 3: Implement the encoder**

Prepend to `crates/spacemouse/src/display/encode.rs`:

```rust
use std::os::raw::c_int;

use crate::display::{Framebuffer, PANEL_FB};
use crate::error::{Error, Result};

pub const HDR_LEN: usize = 512;

/// zlib's `Z_FIXED` strategy. Defined here rather than imported so the build does
/// not depend on which constants `libz-sys` chooses to re-export.
const Z_FIXED: c_int = 4;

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
        let mut s: libz_sys::z_stream = std::mem::zeroed();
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
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/display/mod.rs`, add above the `pub use`:

```rust
pub mod encode;
```

and extend the re-export line:

```rust
pub use encode::{build_header, encode_frame, HDR_LEN};
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 13 tests. The `solid_black_encodes_to_exactly_1222_bytes` test is the one that proves parity with the verified implementation.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse/src/display
git commit -m "feat(spacemouse): Z_FIXED encoder and frame header"
```

---

### Task 3: `Transport` trait and `CaptureTransport`

**Files:**
- Create: `crates/spacemouse/src/display/transport.rs`
- Modify: `crates/spacemouse/src/display/mod.rs`

**Interfaces:**
- Consumes: `Result` from Task 1
- Produces: `trait Transport { fn write_all(&mut self, buf: &[u8]) -> Result<()>; }`; `CaptureTransport` with public field `bytes: Vec<u8>` and `CaptureTransport::new() -> Self`

- [ ] **Step 1: Write the failing test**

Create `crates/spacemouse/src/display/transport.rs` with only:

```rust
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
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p spacemouse capture_transport`
Expected: FAIL — `cannot find type CaptureTransport`.

- [ ] **Step 3: Implement the trait and capture implementation**

Prepend to `crates/spacemouse/src/display/transport.rs`:

```rust
use crate::error::Result;

/// Where a frame's bytes go. Implemented by the real bulk endpoint and by an
/// in-memory capture used to test the encoder without hardware.
pub trait Transport {
    /// Write every byte, or fail. Implementations must never return having written
    /// only part of the buffer — a truncated payload desyncs the device until it is
    /// physically re-enumerated.
    fn write_all(&mut self, buf: &[u8]) -> Result<()>;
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
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/display/mod.rs` add `pub mod transport;` and extend the re-exports with:

```rust
pub use transport::{CaptureTransport, Transport};
```

- [ ] **Step 5: Run the test to verify it passes**

Run: `cargo test -p spacemouse`
Expected: PASS, 14 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse/src/display
git commit -m "feat(spacemouse): transport trait with in-memory capture"
```

---

### Task 4: `Display` — frame sequencing and rate limiting

**Files:**
- Create: `crates/spacemouse/src/display/display.rs`
- Modify: `crates/spacemouse/src/display/mod.rs`

**Interfaces:**
- Consumes: `Framebuffer`, `encode_frame`, `build_header`, `HDR_LEN`, `Transport`, `CaptureTransport`
- Produces: `Display<T: Transport>` with `Display::new(transport: T) -> Self`, `send(&mut self, fb: &Framebuffer) -> Result<()>`, `set_rate_limit(&mut self, bytes_per_sec: Option<u32>)`, `frames_sent(&self) -> u64`, `into_transport(self) -> T`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/display/display.rs` with only:

```rust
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
        assert_eq!(frame_flags(&d.into_transport().bytes), vec![0x15, 0x11, 0x11]);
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
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse display::display`
Expected: FAIL — `cannot find type Display`.

- [ ] **Step 3: Implement `Display`**

Prepend to `crates/spacemouse/src/display/display.rs`:

```rust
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
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/display/mod.rs` add `pub mod display;` and extend the re-exports:

```rust
pub use display::{Display, DEFAULT_RATE_LIMIT};
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 17 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse/src/display
git commit -m "feat(spacemouse): display frame sequencing and byte-rate pacing"
```

---

### Task 5: `UsbTransport` — the real bulk endpoint

**Files:**
- Modify: `crates/spacemouse/src/display/transport.rs`

**Interfaces:**
- Consumes: `Transport`, `Error`, `Result`
- Produces: `UsbTransport::open() -> Result<UsbTransport>`, `UsbTransport::reset(&mut self) -> Result<()>`; constants `VID: u16 = 0x256f`, `PID: u16 = 0xc633`, `IFACE_DISPLAY: u8 = 0`, `EP_DISPLAY: u8 = 0x01`

- [ ] **Step 1: Write the tests**

Append to the `tests` module in `crates/spacemouse/src/display/transport.rs`:

```rust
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
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse device_constants`
Expected: FAIL — `cannot find value VID`.

- [ ] **Step 3: Implement `UsbTransport`**

Append to `crates/spacemouse/src/display/transport.rs` (above the test module):

```rust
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
        let mut handle = rusb::open_device_with_vid_pid(VID, PID).ok_or(Error::DeviceNotFound)?;
        // Harmless if no driver is bound, which is the normal case for interface 0.
        let _ = handle.set_auto_detach_kernel_driver(true);
        handle
            .claim_interface(IFACE_DISPLAY)
            .map_err(|e| Error::Usb(format!("claim interface {IFACE_DISPLAY}: {e}")))?;
        Ok(Self { handle })
    }

    /// Triggers a USB port reset and re-enumeration, which is the only thing that
    /// recovers a desynced panel.
    pub fn reset(&mut self) -> Result<()> {
        self.handle.reset().map_err(|e| Error::Usb(format!("reset: {e}")))
    }
}

impl Transport for UsbTransport {
    fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        let mut off = 0;
        let mut stalls = 0;
        while off < buf.len() {
            match self.handle.write_bulk(EP_DISPLAY, &buf[off..], WRITE_TIMEOUT) {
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
}
```

- [ ] **Step 4: Run the tests**

Run: `cargo test -p spacemouse`
Expected: PASS, 18 tests, 1 ignored.

With the device attached, run: `cargo test -p spacemouse -- --ignored usb_transport`
Expected: PASS, and the panel turns a dark teal.

- [ ] **Step 5: Commit**

```bash
git add crates/spacemouse/src/display/transport.rs
git commit -m "feat(spacemouse): libusb bulk transport with resume-on-timeout"
```

---

### Task 6: `HidTransport` trait, hidraw device, and discovery

**Files:**
- Create: `crates/spacemouse/src/hid.rs`
- Modify: `crates/spacemouse/src/lib.rs`

**Interfaces:**
- Consumes: `Error`, `Result`
- Produces: `trait HidTransport` with `set_feature(&mut self, data: &[u8]) -> Result<()>`, `get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize>`, `write_output(&mut self, data: &[u8]) -> Result<()>`, `read(&mut self, buf: &mut [u8]) -> Result<usize>`; `HidRawDevice::open() -> Result<HidRawDevice>`, `HidRawDevice::path(&self) -> &str`; `MockHid` (cfg(test) and `pub` behind `#[doc(hidden)]`) with `writes: Vec<Vec<u8>>`, `feature_responses: HashMap<u8, Vec<u8>>`, `reads: VecDeque<Vec<u8>>`; `find_hidraw_node() -> Result<String>`; `uevent_matches(contents: &str) -> bool`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/hid.rs` with only:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_our_device_in_a_uevent_file() {
        let ours = "DRIVER=hid-generic\n\
                    HID_ID=0003:0000256F:0000C633\n\
                    HID_NAME=3Dconnexion SpaceMouse Enterprise\n";
        assert!(uevent_matches(ours));
    }

    #[test]
    fn ignores_other_devices() {
        let other = "DRIVER=hid-generic\n\
                     HID_ID=0003:00001532:000000B4\n\
                     HID_NAME=Razer Naga\n";
        assert!(!uevent_matches(other));
    }

    #[test]
    fn mock_hid_records_feature_writes_verbatim() {
        let mut m = MockHid::new();
        m.set_feature(&[0x11, 0x64]).unwrap();
        assert_eq!(m.writes, vec![vec![0x11, 0x64]]);
    }

    #[test]
    fn mock_hid_returns_canned_feature_reads() {
        let mut m = MockHid::new();
        m.feature_responses.insert(0x08, vec![0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
        let mut buf = [0u8; 8];
        let n = m.get_feature(0x08, &mut buf).unwrap();
        assert_eq!(n, 8);
        assert_eq!(&buf[1..8], &[0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse hid`
Expected: FAIL — `cannot find function uevent_matches`.

- [ ] **Step 3: Implement the HID layer**

Prepend to `crates/spacemouse/src/hid.rs`:

```rust
use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::os::fd::AsRawFd;

use crate::error::{Error, Result};

/// The `HID_ID` line the kernel writes for `256f:c633`.
const HID_ID: &str = "HID_ID=0003:0000256F:0000C633";

/// Everything the HID side needs. A trait so configuration and input decoding can be
/// tested without a device.
pub trait HidTransport {
    fn set_feature(&mut self, data: &[u8]) -> Result<()>;
    /// Fills `buf` with the report ID followed by its data. Returns bytes read.
    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize>;
    fn write_output(&mut self, data: &[u8]) -> Result<()>;
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;
}

pub fn uevent_matches(contents: &str) -> bool {
    contents.lines().any(|l| l.trim() == HID_ID)
}

/// The hidraw node number is not stable across a replug, so this rescans sysfs
/// rather than remembering a path.
pub fn find_hidraw_node() -> Result<String> {
    let dir = fs::read_dir("/sys/class/hidraw").map_err(Error::Hid)?;
    let mut names: Vec<String> = dir
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("hidraw"))
        .collect();
    names.sort();

    for name in names {
        let uevent = format!("/sys/class/hidraw/{name}/device/uevent");
        if let Ok(text) = fs::read_to_string(&uevent) {
            if uevent_matches(&text) {
                return Ok(format!("/dev/{name}"));
            }
        }
    }
    Err(Error::DeviceNotFound)
}

pub struct HidRawDevice {
    file: File,
    path: String,
}

impl HidRawDevice {
    pub fn open() -> Result<Self> {
        let path = find_hidraw_node()?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .map_err(Error::Hid)?;
        Ok(Self { file, path })
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

// hidraw ioctl encodings, from <linux/hidraw.h>.
const HIDIOCSFEATURE_DIR: u64 = 3; // _IOC_READ | _IOC_WRITE
const HIDIOCGFEATURE_DIR: u64 = 3;
const HIDRAW_IOC_MAGIC: u64 = b'H' as u64;

fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | (HIDRAW_IOC_MAGIC << 8) | nr
}

impl HidTransport for HidRawDevice {
    fn set_feature(&mut self, data: &[u8]) -> Result<()> {
        let req = ioc(HIDIOCSFEATURE_DIR, 0x06, data.len() as u64);
        let rc = unsafe { libc::ioctl(self.file.as_raw_fd(), req, data.as_ptr()) };
        if rc < 0 {
            return Err(Error::Hid(std::io::Error::last_os_error()));
        }
        Ok(())
    }

    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize> {
        buf.fill(0);
        buf[0] = id;
        let req = ioc(HIDIOCGFEATURE_DIR, 0x07, buf.len() as u64);
        let rc = unsafe { libc::ioctl(self.file.as_raw_fd(), req, buf.as_mut_ptr()) };
        if rc < 0 {
            return Err(Error::Hid(std::io::Error::last_os_error()));
        }
        Ok(rc as usize)
    }

    fn write_output(&mut self, data: &[u8]) -> Result<()> {
        use std::io::Write;
        self.file.write_all(data).map_err(Error::Hid)
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        Read::read(&mut self.file, buf).map_err(Error::Hid)
    }
}

/// Test double. Public but hidden so integration tests and the raw-report journal
/// tests can use it.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct MockHid {
    pub writes: Vec<Vec<u8>>,
    pub outputs: Vec<Vec<u8>>,
    pub feature_responses: HashMap<u8, Vec<u8>>,
    pub reads: VecDeque<Vec<u8>>,
}

impl MockHid {
    pub fn new() -> Self {
        Self::default()
    }
}

impl HidTransport for MockHid {
    fn set_feature(&mut self, data: &[u8]) -> Result<()> {
        self.writes.push(data.to_vec());
        Ok(())
    }

    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize> {
        buf.fill(0);
        buf[0] = id;
        if let Some(data) = self.feature_responses.get(&id) {
            let n = data.len().min(buf.len() - 1);
            buf[1..1 + n].copy_from_slice(&data[..n]);
        }
        Ok(buf.len())
    }

    fn write_output(&mut self, data: &[u8]) -> Result<()> {
        self.outputs.push(data.to_vec());
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        match self.reads.pop_front() {
            Some(r) => {
                let n = r.len().min(buf.len());
                buf[..n].copy_from_slice(&r[..n]);
                Ok(n)
            }
            None => Ok(0),
        }
    }
}
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/lib.rs`, add `pub mod hid;` and extend the re-exports with:

```rust
pub use hid::{HidRawDevice, HidTransport};
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 22 tests, 1 ignored.

- [ ] **Step 6: Verify the ioctl encoding against real hardware**

Write a temporary check to confirm `get_feature` returns the documented identity, then delete it. With the device attached:

```bash
cat > /tmp/ioctl_check.rs <<'EOF'
fn main() {
    use spacemouse::hid::{HidRawDevice, HidTransport};
    let mut d = HidRawDevice::open().unwrap();
    let mut buf = [0u8; 8];
    d.get_feature(0x08, &mut buf).unwrap();
    println!("{:02x?}", &buf[1..8]);
}
EOF
```

Expected output: `[4b, 00, 01, 07, b8, 12, c5]`. If the ioctl encoding is wrong this returns an error or zeros, and the bug must be fixed here before Task 9 depends on it.

- [ ] **Step 7: Commit**

```bash
git add crates/spacemouse/src/hid.rs crates/spacemouse/src/lib.rs
git commit -m "feat(spacemouse): hidraw transport, discovery, and test double"
```

---

### Task 7: Button tables and report decoding

**Files:**
- Create: `crates/spacemouse/src/input/mod.rs`
- Create: `crates/spacemouse/src/input/buttons.rs`
- Create: `crates/spacemouse/src/input/report.rs`
- Modify: `crates/spacemouse/src/lib.rs`

**Interfaces:**
- Consumes: nothing
- Produces: `Event` enum (variants `Motion { x, y, z, rx, ry, rz: i16 }`, `Button { usage: u8, v3dk: u8, name: Option<&'static str>, pressed: bool }`, `ScanCode { code: u16, extended: bool }`, `Disconnected`, `Reconnected`); `v3dk_index(usage: u8) -> u8`; `button_name(usage: u8) -> Option<&'static str>`; `Decoder::new() -> Decoder`, `Decoder::decode(&mut self, buf: &[u8]) -> Vec<Event>`, `Decoder::forget_button_state(&mut self)`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/input/report.rs` with only:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_six_motion_axes_from_a_real_capture() {
        // Capture from the protocol reference §2.1.
        let buf = [0x01, 0xf6, 0xff, 0x00, 0x00, 0x32, 0x00, 0xac, 0xff, 0xeb, 0x00, 0x13, 0x00];
        let events = Decoder::new().decode(&buf);
        assert_eq!(
            events,
            vec![Event::Motion { x: -10, y: 0, z: 50, rx: -84, ry: 235, rz: 19 }]
        );
    }

    #[test]
    fn reports_button_presses_and_releases_by_diffing() {
        let mut d = Decoder::new();
        // usage 13 down: bit 12 of the 31-bit map.
        let down = d.decode(&[0x03, 0x00, 0x10, 0x00, 0x00]);
        assert_eq!(
            down,
            vec![Event::Button { usage: 13, v3dk: 26, name: Some("1"), pressed: true }]
        );

        let up = d.decode(&[0x03, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(
            up,
            vec![Event::Button { usage: 13, v3dk: 26, name: Some("1"), pressed: false }]
        );
    }

    #[test]
    fn an_unchanged_button_map_produces_no_events() {
        let mut d = Decoder::new();
        d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]);
        assert!(d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]).is_empty());
    }

    #[test]
    fn decodes_all_six_scan_code_rollover_slots() {
        // Report 0x1C is Input(Array), Report Size 16, Report Count 6 — six LE16
        // slots, not a single scalar in byte 1.
        let mut buf = [0u8; 13];
        buf[0] = 0x1c;
        buf[1] = 77; // extended key
        buf[3] = 13; // in-map key, second slot
        let events = Decoder::new().decode(&buf);
        assert_eq!(
            events,
            vec![
                Event::ScanCode { code: 77, extended: true },
                Event::ScanCode { code: 13, extended: false },
            ]
        );
    }

    #[test]
    fn empty_scan_code_slots_are_skipped() {
        let mut buf = [0u8; 13];
        buf[0] = 0x1c;
        assert!(Decoder::new().decode(&buf).is_empty());
    }

    #[test]
    fn v3dk_index_is_hid_usage_plus_thirteen() {
        assert_eq!(v3dk_index(1), 14); // MENU
        assert_eq!(v3dk_index(2), 15); // FIT
        assert_eq!(v3dk_index(23), 36); // ESC
        assert_eq!(v3dk_index(31), 44); // MINUS
    }

    #[test]
    fn names_the_confirmed_buttons() {
        assert_eq!(button_name(1), Some("MENU"));
        assert_eq!(button_name(2), Some("FIT"));
        assert_eq!(button_name(23), Some("ESC"));
        assert_eq!(button_name(26), Some("CTRL"));
        assert_eq!(button_name(0), None);
        assert_eq!(button_name(32), None);
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse input`
Expected: FAIL — `cannot find type Decoder`.

- [ ] **Step 3: Write the button tables**

Create `crates/spacemouse/src/input/buttons.rs`:

```rust
/// HID Button usage 1..=31 to 3Dconnexion's `V3DK_*` name.
///
/// The relationship `V3DK index = HID usage + 13` was confirmed at four independent
/// anchor points. It does **not** extend to the keys that appear only in report 0x1C.
const NAMES: [&str; 31] = [
    "MENU", "FIT", "TOP", "LEFT", "RIGHT", "FRONT", "BOTTOM", "BACK", "ROLL_CW", "ROLL_CCW",
    "ISO1", "ISO2", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "ESC", "ALT", "SHIFT",
    "CTRL", "ROTATE", "PAN_ZOOM", "DOM_AXIS", "PLUS", "MINUS",
];

pub fn v3dk_index(usage: u8) -> u8 {
    usage.saturating_add(13)
}

pub fn button_name(usage: u8) -> Option<&'static str> {
    if usage == 0 || usage as usize > NAMES.len() {
        return None;
    }
    Some(NAMES[usage as usize - 1])
}
```

- [ ] **Step 4: Implement the decoder**

Prepend to `crates/spacemouse/src/input/report.rs`:

```rust
use crate::input::buttons::{button_name, v3dk_index};

/// Highest HID Button usage carried by report 0x03's 31-bit map. Codes above this
/// in report 0x1C are keys with no representation in that map.
const MAX_MAPPED_USAGE: u16 = 31;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    Motion { x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16 },
    Button { usage: u8, v3dk: u8, name: Option<&'static str>, pressed: bool },
    ScanCode { code: u16, extended: bool },
    Disconnected,
    Reconnected,
}

/// Turns raw hidraw reports into events. Stateful, because report 0x03 carries the
/// whole button map on every change and presses must be recovered by diffing.
#[derive(Debug, Default)]
pub struct Decoder {
    prev_buttons: u32,
    have_prev: bool,
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call after a reconnect: button state across the gap is unknowable.
    pub fn forget_button_state(&mut self) {
        self.prev_buttons = 0;
        self.have_prev = false;
    }

    pub fn decode(&mut self, buf: &[u8]) -> Vec<Event> {
        let mut out = Vec::new();
        if buf.is_empty() {
            return out;
        }
        match buf[0] {
            0x01 if buf.len() >= 13 => {
                let a: Vec<i16> = (0..6)
                    .map(|i| i16::from_le_bytes([buf[1 + i * 2], buf[2 + i * 2]]))
                    .collect();
                out.push(Event::Motion {
                    x: a[0], y: a[1], z: a[2], rx: a[3], ry: a[4], rz: a[5],
                });
            }
            0x03 if buf.len() >= 5 => {
                let mask = u32::from_le_bytes([buf[1], buf[2], buf[3], buf[4]]);
                let changed = if self.have_prev { mask ^ self.prev_buttons } else { mask };
                for bit in 0..31u8 {
                    if changed & (1 << bit) == 0 {
                        continue;
                    }
                    let usage = bit + 1;
                    out.push(Event::Button {
                        usage,
                        v3dk: v3dk_index(usage),
                        name: button_name(usage),
                        pressed: mask & (1 << bit) != 0,
                    });
                }
                self.prev_buttons = mask;
                self.have_prev = true;
            }
            0x1c => {
                // Six 16-bit array slots, like keyboard rollover.
                for slot in 0..6 {
                    let lo = 1 + slot * 2;
                    if lo + 1 >= buf.len() {
                        break;
                    }
                    let code = u16::from_le_bytes([buf[lo], buf[lo + 1]]);
                    if code == 0 {
                        continue;
                    }
                    out.push(Event::ScanCode { code, extended: code > MAX_MAPPED_USAGE });
                }
            }
            _ => {}
        }
        out
    }
}
```

- [ ] **Step 5: Wire up the module**

Create `crates/spacemouse/src/input/mod.rs`:

```rust
pub mod buttons;
pub mod report;

pub use buttons::{button_name, v3dk_index};
pub use report::{Decoder, Event};
```

In `crates/spacemouse/src/lib.rs` add `pub mod input;` and extend the re-exports:

```rust
pub use input::{Decoder, Event};
```

- [ ] **Step 6: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 29 tests, 1 ignored.

- [ ] **Step 7: Commit**

```bash
git add crates/spacemouse/src/input crates/spacemouse/src/lib.rs
git commit -m "feat(spacemouse): decode motion, buttons and scan-code rollover slots"
```

---

### Task 8: `EventStream` — reads with replug recovery

**Files:**
- Create: `crates/spacemouse/src/input/stream.rs`
- Modify: `crates/spacemouse/src/input/mod.rs`

**Interfaces:**
- Consumes: `HidTransport`, `HidRawDevice`, `Decoder`, `Event`, `find_hidraw_node`
- Produces: `EventStream<T: HidTransport>` with `new(transport: T) -> Self`, `next_events(&mut self) -> Result<Vec<Event>>`; `EventStream::<HidRawDevice>::open() -> Result<EventStream<HidRawDevice>>`; `reconnect(&mut self) -> Result<()>` on the `HidRawDevice` specialisation

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/input/stream.rs` with only:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::MockHid;

    #[test]
    fn drains_queued_reports_in_order() {
        let mut hid = MockHid::new();
        hid.reads.push_back(vec![0x01, 0xf6, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        hid.reads.push_back(vec![0x03, 0x01, 0x00, 0x00, 0x00]);

        let mut s = EventStream::new(hid);
        assert!(matches!(s.next_events().unwrap()[0], Event::Motion { x: -10, .. }));
        assert!(matches!(s.next_events().unwrap()[0], Event::Button { usage: 1, .. }));
    }

    #[test]
    fn an_empty_read_yields_no_events_rather_than_blocking_forever() {
        let mut s = EventStream::new(MockHid::new());
        assert!(s.next_events().unwrap().is_empty());
    }

    #[test]
    #[ignore = "requires the device"]
    fn reads_live_reports() {
        let mut s = EventStream::<crate::hid::HidRawDevice>::open().unwrap();
        // Push the cap while this runs.
        for _ in 0..50 {
            let _ = s.next_events();
        }
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse stream`
Expected: FAIL — `cannot find type EventStream`.

- [ ] **Step 3: Implement `EventStream`**

Prepend to `crates/spacemouse/src/input/stream.rs`:

```rust
use std::thread;
use std::time::Duration;

use crate::error::Result;
use crate::hid::{HidRawDevice, HidTransport};
use crate::input::{Decoder, Event};

const REPORT_BUF: usize = 64;
const RECONNECT_INTERVAL: Duration = Duration::from_millis(300);

pub struct EventStream<T: HidTransport> {
    transport: T,
    decoder: Decoder,
}

impl<T: HidTransport> EventStream<T> {
    pub fn new(transport: T) -> Self {
        Self { transport, decoder: Decoder::new() }
    }

    /// Read one report and decode it. A single report can yield several events —
    /// multiple buttons can change at once, and report 0x1C carries six slots.
    pub fn next_events(&mut self) -> Result<Vec<Event>> {
        let mut buf = [0u8; REPORT_BUF];
        let n = self.transport.read(&mut buf)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        Ok(self.decoder.decode(&buf[..n]))
    }
}

impl EventStream<HidRawDevice> {
    pub fn open() -> Result<Self> {
        Ok(Self::new(HidRawDevice::open()?))
    }

    /// Block until the device reappears after a replug, then resume.
    ///
    /// Re-enumeration gives the node a new number, so this rescans sysfs rather than
    /// reopening the old path. Button state is discarded: what happened while the
    /// device was gone is unknowable.
    pub fn reconnect(&mut self) -> Result<()> {
        loop {
            match HidRawDevice::open() {
                Ok(dev) => {
                    self.transport = dev;
                    self.decoder.forget_button_state();
                    return Ok(());
                }
                Err(_) => thread::sleep(RECONNECT_INTERVAL),
            }
        }
    }

    pub fn path(&self) -> &str {
        self.transport.path()
    }
}
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/input/mod.rs` add `pub mod stream;` and extend the re-exports:

```rust
pub use stream::EventStream;
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 31 tests, 2 ignored.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse/src/input
git commit -m "feat(spacemouse): event stream with replug recovery"
```

---

### Task 9: `Config` — brightness, LED, base configuration

**Files:**
- Create: `crates/spacemouse/src/config.rs`
- Modify: `crates/spacemouse/src/lib.rs`

**Interfaces:**
- Consumes: `HidTransport`, `MockHid`, `Error`, `Result`
- Produces: `Config<T: HidTransport>` with `new(transport: T) -> Self`, `set_brightness(&mut self, level: u8) -> Result<()>`, `set_led(&mut self, mask: u8) -> Result<()>`, `apply_base_configuration(&mut self) -> Result<()>`, `identity(&mut self) -> Result<[u8; 7]>`, `raw_sensors(&mut self) -> Result<([u8; 7], [u8; 7])>`, `transport_mut(&mut self) -> &mut T`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/config.rs` with only:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::MockHid;

    #[test]
    fn base_configuration_sends_the_three_documented_writes_in_order() {
        let mut c = Config::new(MockHid::new());
        c.apply_base_configuration().unwrap();
        assert_eq!(
            c.transport_mut().writes,
            vec![
                vec![0x11, 0x64],
                vec![0x14, 0xfc, 0xff, 0x07, 0x1c],
                vec![0x15, 0x64],
            ]
        );
    }

    #[test]
    fn brightness_is_a_two_byte_feature_report() {
        let mut c = Config::new(MockHid::new());
        c.set_brightness(50).unwrap();
        assert_eq!(c.transport_mut().writes, vec![vec![0x11, 50]]);
    }

    #[test]
    fn brightness_above_100_is_rejected_rather_than_clamped() {
        let mut c = Config::new(MockHid::new());
        let err = c.set_brightness(101).unwrap_err();
        assert!(matches!(err, Error::Range { what: "brightness", got: 101, max: 100 }));
        assert!(c.transport_mut().writes.is_empty(), "must not write on rejection");
    }

    #[test]
    fn led_is_an_output_report_carrying_a_two_bit_mask() {
        // The descriptor declares two LED-page usages (0x4B, 0x4C) as 2 output bits.
        let mut c = Config::new(MockHid::new());
        c.set_led(0b11).unwrap();
        assert_eq!(c.transport_mut().outputs, vec![vec![0x04, 0x03]]);
    }

    #[test]
    fn led_mask_above_two_bits_is_rejected() {
        let mut c = Config::new(MockHid::new());
        assert!(matches!(
            c.set_led(4).unwrap_err(),
            Error::Range { what: "led mask", got: 4, max: 3 }
        ));
    }

    #[test]
    fn identity_returns_the_seven_data_bytes() {
        let mut hid = MockHid::new();
        hid.feature_responses.insert(0x08, vec![0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
        let mut c = Config::new(hid);
        assert_eq!(c.identity().unwrap(), [0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse config`
Expected: FAIL — `cannot find type Config`.

- [ ] **Step 3: Implement `Config`**

Prepend to `crates/spacemouse/src/config.rs`:

```rust
use crate::error::{Error, Result};
use crate::hid::HidTransport;

pub const REPORT_BRIGHTNESS: u8 = 0x11;
pub const REPORT_BEHAVIOUR: u8 = 0x14;
pub const REPORT_UNKNOWN_15: u8 = 0x15;
pub const REPORT_IDENTITY: u8 = 0x08;
pub const REPORT_SENSOR_A: u8 = 0x09;
pub const REPORT_SENSOR_B: u8 = 0x0A;
pub const REPORT_LED_OUTPUT: u8 = 0x04;

pub struct Config<T: HidTransport> {
    transport: T,
}

impl<T: HidTransport> Config<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    pub fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// LCD brightness on a 0..=100 scale.
    pub fn set_brightness(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::Range { what: "brightness", got: level as u32, max: 100 });
        }
        self.transport.set_feature(&[REPORT_BRIGHTNESS, level])
    }

    /// Status LEDs. Bit 0 is usage 0x4B, bit 1 is usage 0x4C.
    pub fn set_led(&mut self, mask: u8) -> Result<()> {
        if mask > 0b11 {
            return Err(Error::Range { what: "led mask", got: mask as u32, max: 3 });
        }
        self.transport.write_output(&[REPORT_LED_OUTPUT, mask])
    }

    /// The three constant writes the vendor driver applies to this product ID at
    /// startup. On a host that has never run 3Dconnexion software, reports 0x14 and
    /// 0x15 read back as `00 00 00 00` and `af` beforehand, so this genuinely changes
    /// device state rather than re-asserting a default.
    pub fn apply_base_configuration(&mut self) -> Result<()> {
        self.transport.set_feature(&[REPORT_BRIGHTNESS, 0x64])?;
        self.transport.set_feature(&[REPORT_BEHAVIOUR, 0xfc, 0xff, 0x07, 0x1c])?;
        self.transport.set_feature(&[REPORT_UNKNOWN_15, 0x64])?;
        Ok(())
    }

    fn read7(&mut self, id: u8) -> Result<[u8; 7]> {
        let mut buf = [0u8; 8];
        self.transport.get_feature(id, &mut buf)?;
        let mut out = [0u8; 7];
        out.copy_from_slice(&buf[1..8]);
        Ok(out)
    }

    /// Static device identity. Reads `4b 00 01 07 b8 12 c5` on the reference unit.
    pub fn identity(&mut self) -> Result<[u8; 7]> {
        self.read7(REPORT_IDENTITY)
    }

    /// Live raw values from the six-DoF optical sensor. These change between reads
    /// with the cap untouched, so they are telemetry, not stored calibration.
    pub fn raw_sensors(&mut self) -> Result<([u8; 7], [u8; 7])> {
        Ok((self.read7(REPORT_SENSOR_A)?, self.read7(REPORT_SENSOR_B)?))
    }
}
```

- [ ] **Step 4: Export the module**

In `crates/spacemouse/src/lib.rs` add `pub mod config;` and extend the re-exports:

```rust
pub use config::Config;
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p spacemouse`
Expected: PASS, 37 tests, 2 ignored.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse/src/config.rs crates/spacemouse/src/lib.rs
git commit -m "feat(spacemouse): configuration channel"
```

---

### Task 10: Raw report access behind the `raw-reports` feature

**Files:**
- Create: `crates/spacemouse/src/raw.rs`
- Modify: `crates/spacemouse/src/lib.rs`
- Modify: `crates/spacemouse/src/config.rs`

**Interfaces:**
- Consumes: `Config`, `HidTransport`, `Result`
- Produces: `RiskAcknowledged::i_understand_this_may_permanently_alter_the_device() -> RiskAcknowledged`; `Config::raw(&mut self, ack: RiskAcknowledged) -> RawAccess<'_, T>`; `RawAccess` with `get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>>`, `set_feature(&mut self, id: u8, data: &[u8]) -> Result<()>`, `send_output(&mut self, id: u8, data: &[u8]) -> Result<()>`, `snapshot(&mut self) -> Result<Snapshot>`, `restore(&mut self, s: &Snapshot) -> Result<RestoreReport>`; `Snapshot { reports: BTreeMap<u8, Vec<u8>> }`; `RestoreReport { restored: Vec<u8>, unrestorable: Vec<u8> }`; `READABLE_REPORTS: [(u8, usize); 8]`; `WRITE_ONLY_UNKNOWN: [u8; 4]`

- [ ] **Step 1: Write the failing tests**

Create `crates/spacemouse/src/raw.rs` with only:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::hid::MockHid;

    fn ack() -> RiskAcknowledged {
        RiskAcknowledged::i_understand_this_may_permanently_alter_the_device()
    }

    #[test]
    fn snapshot_reads_every_readable_report() {
        let mut c = Config::new(MockHid::new());
        let snap = c.raw(ack()).snapshot().unwrap();
        for (id, _) in READABLE_REPORTS {
            assert!(snap.reports.contains_key(&id), "missing report 0x{id:02x}");
        }
    }

    #[test]
    fn restore_rewrites_read_write_reports_and_names_the_rest() {
        let mut c = Config::new(MockHid::new());
        let mut snap = Snapshot::default();
        snap.reports.insert(0x14, vec![0xfc, 0xff, 0x07, 0x1c]);
        snap.reports.insert(0x15, vec![0x64]);
        snap.reports.insert(0x08, vec![0; 7]); // read-only, cannot be restored

        let report = c.raw(ack()).restore(&snap).unwrap();
        assert_eq!(report.restored, vec![0x14, 0x15]);
        assert_eq!(report.unrestorable, vec![0x08]);
        assert_eq!(
            c.transport_mut().writes,
            vec![vec![0x14, 0xfc, 0xff, 0x07, 0x1c], vec![0x15, 0x64]]
        );
    }

    #[test]
    fn set_feature_prefixes_the_report_id() {
        let mut c = Config::new(MockHid::new());
        c.raw(ack()).set_feature(0x0b, &[0x01]).unwrap();
        assert_eq!(c.transport_mut().writes, vec![vec![0x0b, 0x01]]);
    }

    #[test]
    fn the_four_unidentified_reports_are_listed_for_the_calibration_hunt() {
        assert_eq!(WRITE_ONLY_UNKNOWN, [0x05, 0x07, 0x0b, 0x19]);
    }

    /// The risk token cannot be constructed without naming the risk.
    ///
    /// ```compile_fail
    /// let ack = spacemouse::raw::RiskAcknowledged(());
    /// ```
    #[allow(dead_code)]
    fn risk_token_is_not_constructible_externally() {}
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p spacemouse --features raw-reports raw`
Expected: FAIL — `cannot find type RiskAcknowledged`.

- [ ] **Step 3: Implement raw access**

Prepend to `crates/spacemouse/src/raw.rs`:

```rust
use std::collections::BTreeMap;

use crate::config::Config;
use crate::error::Result;
use crate::hid::HidTransport;

/// Reports that answer a read, with their data length in bytes.
pub const READABLE_REPORTS: [(u8, usize); 8] = [
    (0x06, 1), (0x08, 7), (0x09, 7), (0x0A, 7),
    (0x13, 1), (0x14, 4), (0x15, 1), (0x1A, 7),
];

/// Reports that accept a write but never answer a read, and whose effect is unknown.
/// One of these is suspected to trigger the sensor calibration the vendor's Windows
/// application exposes. Because they cannot be read back, a change to them cannot be
/// undone from the host.
pub const WRITE_ONLY_UNKNOWN: [u8; 4] = [0x05, 0x07, 0x0b, 0x19];

/// Reports that can be read *and* written, and are therefore restorable.
const RESTORABLE: [u8; 2] = [0x14, 0x15];

/// Proof the caller has read the risk. The field is private, so the only way to
/// obtain one is to call the constructor by its full name.
pub struct RiskAcknowledged(());

impl RiskAcknowledged {
    /// Reports 0x05, 0x07, 0x0B and 0x19 are write-only and unidentified. One may
    /// trigger sensor calibration; any may alter factory calibration irreversibly.
    /// Write-only reports cannot be read back, so there is no restore path.
    #[allow(clippy::self_named_constructors)]
    pub fn i_understand_this_may_permanently_alter_the_device() -> Self {
        Self(())
    }
}

/// Every readable report, captured as a before/after reference point.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub reports: BTreeMap<u8, Vec<u8>>,
}

impl Snapshot {
    /// Report IDs whose contents differ between two snapshots.
    pub fn diff(&self, other: &Snapshot) -> Vec<u8> {
        let mut changed = Vec::new();
        for (id, before) in &self.reports {
            if other.reports.get(id) != Some(before) {
                changed.push(*id);
            }
        }
        changed
    }
}

/// What `restore` actually managed to put back.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RestoreReport {
    pub restored: Vec<u8>,
    /// Present in the snapshot but not writable — reported rather than silently skipped.
    pub unrestorable: Vec<u8>,
}

pub struct RawAccess<'a, T: HidTransport> {
    pub(crate) config: &'a mut Config<T>,
}

impl<T: HidTransport> RawAccess<'_, T> {
    pub fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; len + 1];
        self.config.transport_mut().get_feature(id, &mut buf)?;
        Ok(buf[1..].to_vec())
    }

    pub fn set_feature(&mut self, id: u8, data: &[u8]) -> Result<()> {
        let mut msg = Vec::with_capacity(data.len() + 1);
        msg.push(id);
        msg.extend_from_slice(data);
        self.config.transport_mut().set_feature(&msg)
    }

    pub fn send_output(&mut self, id: u8, data: &[u8]) -> Result<()> {
        let mut msg = Vec::with_capacity(data.len() + 1);
        msg.push(id);
        msg.extend_from_slice(data);
        self.config.transport_mut().write_output(&msg)
    }

    pub fn snapshot(&mut self) -> Result<Snapshot> {
        let mut reports = BTreeMap::new();
        for (id, len) in READABLE_REPORTS {
            if let Ok(data) = self.get_feature(id, len) {
                reports.insert(id, data);
            }
        }
        Ok(Snapshot { reports })
    }

    pub fn restore(&mut self, s: &Snapshot) -> Result<RestoreReport> {
        let mut report = RestoreReport::default();
        for (id, data) in &s.reports {
            if RESTORABLE.contains(id) {
                self.set_feature(*id, data)?;
                report.restored.push(*id);
            } else {
                report.unrestorable.push(*id);
            }
        }
        Ok(report)
    }
}
```

- [ ] **Step 4: Add the accessor to `Config`**

Append to `crates/spacemouse/src/config.rs`, inside `impl<T: HidTransport> Config<T>`:

```rust
    /// Access to unidentified and potentially destructive device registers.
    ///
    /// Deliberately unreachable from the rest of this type: obtaining a
    /// [`RiskAcknowledged`](crate::raw::RiskAcknowledged) requires naming the risk.
    #[cfg(feature = "raw-reports")]
    pub fn raw(&mut self, _ack: crate::raw::RiskAcknowledged) -> crate::raw::RawAccess<'_, T> {
        crate::raw::RawAccess { config: self }
    }
```

- [ ] **Step 5: Export the module**

In `crates/spacemouse/src/lib.rs`, add:

```rust
#[cfg(feature = "raw-reports")]
pub mod raw;
```

- [ ] **Step 6: Run the tests to verify they pass**

Run: `cargo test -p spacemouse --features raw-reports`
Expected: PASS, 42 tests, 2 ignored.

Run: `cargo test -p spacemouse`
Expected: PASS, 37 tests — the raw module compiles out entirely without the feature.

- [ ] **Step 7: Commit**

```bash
git add crates/spacemouse/src/raw.rs crates/spacemouse/src/config.rs crates/spacemouse/src/lib.rs
git commit -m "feat(spacemouse): gated raw report access with snapshot and restore"
```

---

### Task 11: `smctl` CLI

**Files:**
- Create: `crates/spacemouse/src/bin/smctl.rs`
- Modify: `crates/spacemouse/Cargo.toml`

**Interfaces:**
- Consumes: everything above
- Produces: the `smctl` binary

- [ ] **Step 1: Add `clap`**

In `crates/spacemouse/Cargo.toml`, add to `[dependencies]`:

```toml
clap = { version = "4", features = ["derive"] }
```

- [ ] **Step 2: Write the CLI**

Create `crates/spacemouse/src/bin/smctl.rs`:

```rust
//! Command-line access to the SpaceMouse Enterprise.

use std::io::{Read, Write};

use clap::{Parser, Subcommand};
use spacemouse::config::Config;
use spacemouse::display::{Display, Framebuffer, UsbTransport, PANEL_H, PANEL_W};
use spacemouse::hid::HidRawDevice;
use spacemouse::input::{Event, EventStream};

#[derive(Parser)]
#[command(name = "smctl", about = "Drive the 3Dconnexion SpaceMouse Enterprise")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Fill the panel with a solid colour, as r,g,b
    Fill { rgb: String },
    /// Stream raw 640x150 RGB24 frames from stdin until EOF
    Stream {
        #[arg(long, default_value_t = 48)]
        kbps: u32,
    },
    /// USB-reset the device, recovering a desynced panel
    Reset,
    /// LCD brightness, 0..=100
    Brightness { level: u8 },
    /// Status LED mask, 0..=3
    Led { mask: u8 },
    /// Apply the vendor base configuration sequence
    Init,
    /// Identity and live sensor reports
    Info,
    /// Decode motion, buttons and scan codes until interrupted
    Monitor,
}

fn parse_rgb(s: &str) -> Result<(u8, u8, u8), String> {
    let p: Vec<&str> = s.split(',').collect();
    if p.len() != 3 {
        return Err("expected r,g,b".into());
    }
    let v: Result<Vec<u8>, _> = p.iter().map(|c| c.trim().parse::<u8>()).collect();
    let v = v.map_err(|e| e.to_string())?;
    Ok((v[0], v[1], v[2]))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Fill { rgb } => {
            let (r, g, b) = parse_rgb(&rgb)?;
            let mut fb = Framebuffer::new();
            for y in 0..PANEL_H as u16 {
                for x in 0..PANEL_W as u16 {
                    fb.put_px(x, y, r, g, b);
                }
            }
            Display::new(UsbTransport::open()?).send(&fb)?;
        }
        Cmd::Stream { kbps } => {
            let mut d = Display::new(UsbTransport::open()?);
            d.set_rate_limit(if kbps == 0 { None } else { Some(kbps * 1024) });
            let mut fb = Framebuffer::new();
            let mut rgb = vec![0u8; PANEL_W * PANEL_H * 3];
            let mut stdin = std::io::stdin().lock();
            // Never abandon a frame part-way: each iteration reads a whole frame and
            // sends it whole, so an EOF between frames is always a clean stop.
            while stdin.read_exact(&mut rgb).is_ok() {
                fb.from_rgb24(&rgb)?;
                d.send(&fb)?;
            }
        }
        Cmd::Reset => {
            UsbTransport::open()?.reset()?;
            println!("reset");
        }
        Cmd::Brightness { level } => {
            Config::new(HidRawDevice::open()?).set_brightness(level)?;
        }
        Cmd::Led { mask } => {
            Config::new(HidRawDevice::open()?).set_led(mask)?;
        }
        Cmd::Init => {
            Config::new(HidRawDevice::open()?).apply_base_configuration()?;
            println!("base configuration applied");
        }
        Cmd::Info => {
            let dev = HidRawDevice::open()?;
            println!("node     {}", dev.path());
            let mut c = Config::new(dev);
            println!("identity {:02x?}", c.identity()?);
            let (a, b) = c.raw_sensors()?;
            println!("sensor A {a:02x?}\nsensor B {b:02x?}");
        }
        Cmd::Monitor => {
            let mut s = EventStream::<HidRawDevice>::open()?;
            let mut out = std::io::stdout().lock();
            loop {
                match s.next_events() {
                    Ok(events) => {
                        for e in events {
                            match e {
                                Event::Motion { x, y, z, rx, ry, rz } => writeln!(
                                    out,
                                    "motion  X{x:+5} Y{y:+5} Z{z:+5}  Rx{rx:+5} Ry{ry:+5} Rz{rz:+5}"
                                )?,
                                Event::Button { usage, v3dk, name, pressed } => writeln!(
                                    out,
                                    "button  {:<10} usage {usage:2}  V3DK {v3dk:2}  {}",
                                    name.unwrap_or("?"),
                                    if pressed { "DOWN" } else { "up" }
                                )?,
                                Event::ScanCode { code, extended } => writeln!(
                                    out,
                                    "scan    {code}{}",
                                    if extended { "  EXTENDED" } else { "" }
                                )?,
                                other => writeln!(out, "{other:?}")?,
                            }
                        }
                        out.flush()?;
                    }
                    Err(_) => {
                        eprintln!("device gone — waiting");
                        s.reconnect()?;
                        eprintln!("reconnected on {}", s.path());
                    }
                }
            }
        }
    }
    Ok(())
}
```

- [ ] **Step 3: Build and check**

Run: `cargo build -p spacemouse --bins`
Expected: builds with no errors.

Run: `cargo clippy -p spacemouse --all-targets -- -D warnings`
Expected: no warnings.

- [ ] **Step 4: Verify against hardware**

With the device attached and the udev rules from `linux/` installed:

```bash
cargo run -p spacemouse --bin smctl -- info
cargo run -p spacemouse --bin smctl -- brightness 100
cargo run -p spacemouse --bin smctl -- fill 0,40,80
cargo run -p spacemouse --bin smctl -- led 1
cargo run -p spacemouse --bin smctl -- monitor      # push the cap, press buttons
```

Expected: `info` prints identity `[4b, 00, 01, 07, b8, 12, c5]`; `fill` turns the panel dark teal; `monitor` prints motion and button lines, including `EXTENDED` for keys outside the 31-bit map.

Cross-check the encoder against the known-good C implementation:

```bash
cd linux && ./sme-panel --pattern black --dry-run /tmp/c.bin && cd ..
# payload must be 1222 bytes, matching the Rust golden test
python3 -c "print(len(open('/tmp/c.bin','rb').read()) - 512)"
```

Expected: `1222`.

- [ ] **Step 5: Verify replug recovery**

Run `cargo run -p spacemouse --bin smctl -- monitor`, unplug the device, plug it back in.
Expected: prints `device gone — waiting` then `reconnected on /dev/hidrawN`, and keeps decoding. It must not exit.

- [ ] **Step 6: Commit**

```bash
git add crates/spacemouse
git commit -m "feat(spacemouse): smctl command-line interface"
```

---

### Task 12: Documentation and parity check

**Files:**
- Create: `crates/spacemouse/README.md`
- Modify: `linux/README.md`
- Modify: `README.md`

**Interfaces:**
- Consumes: everything
- Produces: no code

- [ ] **Step 1: Write the crate README**

Create `crates/spacemouse/README.md` covering: what the crate does, the `Z_FIXED` requirement and why, the single-writer rule for the display, the udev rules needed (pointing at `linux/99-3dconnexion-spacemouse.rules` and `linux/99-spacemouse-no-pointer.rules`), a `Framebuffer` → `Display::send` example, and a section on the `raw-reports` feature that states plainly that write-only reports cannot be restored.

- [ ] **Step 2: Cross-link from the existing docs**

In the root `README.md`, add `crates/spacemouse/` to the repository layout block and to the Documents table.

In `linux/README.md`, add a note at the top that these C tools are the reference implementation and that `crates/spacemouse` supersedes them.

- [ ] **Step 3: Confirm parity before retiring anything**

Verify each C tool capability has a Rust equivalent: `sme-panel --pattern`/`--rgb24`/`--stream`/`--reset` → `smctl fill`/`stream`/`reset`; `sme-hid info`/`init`/`brightness`/`led`/`monitor` → the same `smctl` subcommands.

Note in `linux/README.md` anything not yet ported. `sme-render.py`, `sme-keymap.py` and `verify-encoder.py` stay as-is — they are frame sources and test tooling, not device access, and are still useful.

- [ ] **Step 4: Run the full suite one final time**

```bash
cargo test -p spacemouse
cargo test -p spacemouse --features raw-reports
cargo clippy -p spacemouse --all-targets --all-features -- -D warnings
cargo fmt --check
```

Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/spacemouse/README.md linux/README.md README.md
git commit -m "docs(spacemouse): crate README and cross-links"
```

---

## Self-Review

**Spec coverage.** Every section of the spec maps to a task: module layout → Tasks 1–10; public API → Tasks 1, 4, 7, 8, 9; invariants → Task 4 (single writer, atomic frame), Task 9 (range rejection), Task 10 (raw isolation, `compile_fail` doctest); raw device access → Task 10; the encoder and its `libz-sys` decision → Task 2; testing, all seven wire-format assertions plus both golden tests → Tasks 1, 2, 4; CLI → Task 11; definition of done → Tasks 11 and 12.

**Two spec items deferred deliberately, and why.** The raw-write journal to `$XDG_STATE_HOME` and the `smctl raw` subcommands (`snapshot`, `diff`, `set`, `restore`, `calibration-probe`) are *not* in this plan. Task 10 builds the library capability they need — `snapshot`, `restore`, `diff` and the risk token all exist and are tested — but the journalling side-effect and the CLI surface belong with the calibration investigation, which is an experiment with its own procedure rather than part of the core crate. Splitting it keeps this plan's deliverable coherent. It needs a short follow-up plan before any unidentified report is written on real hardware, and Task 11's CLI deliberately exposes no way to write one.

**Placeholder scan.** No TBDs, no "add error handling", no "similar to Task N". Every code step carries the actual code.

**Type consistency.** `Framebuffer::as_bytes`, `encode_frame`, `build_header`, `Transport::write_all`, `HidTransport::{set_feature, get_feature, write_output, read}`, `Decoder::decode`, `Config::transport_mut` and `RawAccess.config` are spelled identically everywhere they appear. `Display<T>` is generic in Tasks 4, 5 and 11 alike. `MockHid` field names (`writes`, `outputs`, `feature_responses`, `reads`) match between Tasks 6, 9 and 10.

**One risk to watch during execution.** Task 6's hidraw ioctl encoding is hand-rolled rather than taken from a binding crate, and a wrong `_IOC` direction or size silently returns zeros instead of failing loudly. Step 6 of that task exists specifically to catch it against the known identity value before Tasks 9 and 10 build on it.
