#!/usr/bin/env python3
"""Offline check of a sme-panel --dry-run capture, before any of it reaches hardware.

The firmware's inflate implements only stored and fixed-Huffman blocks; a dynamic
block is silently discarded, so an encoder fault is invisible on the device. This
parses the wire bytes instead and asserts every property the panel depends on.

    ./sme-panel --pattern probe --dry-run /tmp/frame.bin
    ./verify-encoder.py /tmp/frame.bin
"""

import sys
import zlib

PANEL_W, PANEL_H = 640, 150
PANEL_FB = 192512  # 0x2F000, not 0x2EE00 as the protocol doc's hex claims
HDR_LEN = 512

BTYPE = {0: "stored", 1: "fixed Huffman", 2: "dynamic Huffman", 3: "reserved"}


def fail(msg):
    print(f"  FAIL  {msg}")
    return 1


def ok(msg):
    print(f"  ok    {msg}")
    return 0


def check(path):
    """Walk every frame in the capture. A stream is just frames back to back."""
    data = open(path, "rb").read()
    print(f"{path}: {len(data)} bytes")
    bad, off, n = 0, 0, 0
    while off < len(data):
        used, rc = check_frame(data, off, n)
        bad += rc
        if used <= 0:
            break
        off += used
        n += 1
    if n > 1:
        print(f"  info  {n} frames in this capture")
    return bad


def check_frame(data, off, index):
    """Verify one header+payload pair. Returns (bytes consumed, failure count)."""
    bad = 0
    if len(data) - off < HDR_LEN:
        return -1, fail(f"frame {index}: shorter than a header")

    hdr = data[off:off + HDR_LEN]

    # --- header, section 3.3 ---
    flags = hdr[0]
    declared = int.from_bytes(hdr[2:6], "little")
    rest = data[off + HDR_LEN:off + HDR_LEN + declared]
    if index:
        print(f"  --- frame {index} ---")

    if flags not in (0x11, 0x15):
        bad += fail(f"flags 0x{flags:02x} is neither 0x11 nor 0x15")
    elif index == 0:
        bad += ok(f"flags 0x{flags:02x} (compressed={bool(flags & 1)}, slide={bool(flags & 4)})")
    elif flags & 0x04:
        # Section 3.3: leaving 0x04 set replays the wipe transition on every frame.
        bad += fail(f"flags 0x{flags:02x} — slide bit 0x04 set on frame {index}, not just the first")
    else:
        bad += ok(f"flags 0x{flags:02x} (no slide, correct after frame 0)")
    bad += ok("byte 1 = 0x0f") if hdr[1] == 0x0F else fail(f"byte 1 = 0x{hdr[1]:02x}, expected 0x0f")
    bad += ok("bytes 6..10 zero") if hdr[6:11] == b"\0" * 5 else fail("bytes 6..10 not zero")
    bad += ok("const 0x013F / 0x00EF / 0x0f at 11..15") \
        if hdr[11:16] == bytes([0x3F, 0x01, 0xEF, 0x00, 0x0F]) else fail(f"consts wrong: {hdr[11:16].hex(' ')}")
    bad += ok("bytes 16..511 zero") if hdr[16:] == b"\0" * (HDR_LEN - 16) else fail("padding not zero")
    bad += ok(f"declared payload {declared} B == actual {len(rest)} B") \
        if declared == len(rest) else fail(f"declared {declared} B but only {len(rest)} B follow")

    if not rest:
        return -1, bad + fail("no payload")

    # --- deflate block types, section 3.2 ---
    # Walk only the first block header; that is where Z_FIXED shows up. Bits are
    # LSB-first within each byte: BFINAL then a 2-bit BTYPE.
    b0 = rest[0]
    btype = (b0 >> 1) & 0b11
    bad += ok(f"first block: {BTYPE[btype]} (BFINAL={b0 & 1})") if btype in (0, 1) \
        else fail(f"first block is {BTYPE[btype]} — the firmware DISCARDS this silently")

    # --- round-trip ---
    try:
        fb = zlib.decompress(rest, -15)  # raw deflate; the Adler-32 trailer is ignored
    except zlib.error as e:
        return -1, bad + fail(f"raw inflate failed: {e}")
    bad += ok(f"inflates to {len(fb)} B") if len(fb) == PANEL_FB \
        else fail(f"inflates to {len(fb)} B, expected {PANEL_FB}")

    # --- Adler-32 trailer, big-endian, over the uncompressed framebuffer ---
    d = zlib.decompressobj(-15)
    d.decompress(rest)
    trailer = d.unused_data
    if len(trailer) == 4:
        want, got = zlib.adler32(fb) & 0xFFFFFFFF, int.from_bytes(trailer, "big")
        bad += ok(f"Adler-32 trailer 0x{got:08x} matches") if want == got \
            else fail(f"Adler-32 trailer 0x{got:08x} != 0x{want:08x}")
    else:
        bad += fail(f"expected a 4-byte Adler-32 trailer, found {len(trailer)} bytes")

    bad += ok("trailing 512 B of the framebuffer are zero") if fb[PANEL_W * 2 * PANEL_H:] == b"\0" * 512 \
        else fail("padding after the pixel data is not zero")

    ratio = PANEL_FB / len(rest)
    print(f"  info  payload {len(rest)} B, {ratio:.1f}x compression, "
          f"~{13.3 + len(rest) / 270e3 * 1000:.0f} ms/frame predicted")
    return HDR_LEN + declared, bad


def preview(path, out):
    """Decode a capture back into a PNG so the pixels can be eyeballed offline."""
    from PIL import Image

    data = open(path, "rb").read()
    declared = int.from_bytes(data[2:6], "little")
    fb = zlib.decompress(data[HDR_LEN:HDR_LEN + declared], -15)
    img = Image.new("RGB", (PANEL_W, PANEL_H))
    px = img.load()
    for y in range(PANEL_H):
        row = fb[y * PANEL_W * 2:(y + 1) * PANEL_W * 2]
        for x in range(PANEL_W):
            v = row[x * 2] | (row[x * 2 + 1] << 8)
            b, g, r = (v >> 11) & 0x1F, (v >> 5) & 0x3F, v & 0x1F
            px[x, y] = (r << 3 | r >> 2, g << 2 | g >> 4, b << 3 | b >> 2)
    img.save(out)
    print(f"  info  wrote {out} — decoded straight from the wire bytes")


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    rc = check(sys.argv[1])
    if len(sys.argv) > 2:
        preview(sys.argv[1], sys.argv[2])
    print("PASS" if rc == 0 else f"{rc} FAILURE(S)")
    sys.exit(1 if rc else 0)
