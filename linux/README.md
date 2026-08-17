# Linux client

A working Linux client for the SpaceMouse Enterprise: the 640×150 LCD, the motion data
from the cap, the buttons, and the on-device configuration channel. Everything here was
verified on real hardware (Arch Linux 7.0.9, firmware `bcdDevice = 0x0442`).

The protocol itself is documented in
[../SpaceMouse-Enterprise-Protocol.md](../SpaceMouse-Enterprise-Protocol.md); this is the
implementation.

> **Superseded by [`crates/spacemouse`](../crates/spacemouse/README.md).** These C tools
> were written to get the stack working and prove the protocol on real hardware — that
> job is done, and they are kept here as the verified reference implementation the Rust
> crate was built and checked against. For new work, use `crates/spacemouse` and its
> `smctl` CLI instead. See "Parity with `crates/spacemouse`" below for what has and has
> not been carried over.

## Build and install

```sh
make                    # needs libusb-1.0, zlib, a C compiler
make install-udev       # one-time, needs root
```

`make install-udev` installs `99-3dconnexion-spacemouse.rules`, which grants the session
access to both `/dev/bus/usb/...` (the LCD, via libusb) and `/dev/hidraw*` (everything
else). Without it both devices are root-only.

You almost certainly also want:

```sh
sudo install -m 0644 99-spacemouse-no-pointer.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=input
```

Out of the box the kernel exports the device as a tablet *and* a keyboard, so **pushing the
cap moves the mouse pointer and the buttons type**. That rule tells libinput to ignore it;
`/dev/hidraw*` is unaffected. **Replug the device afterwards** — libinput only reads the
property when a device is added. See the protocol reference, §1 "Linux notes".

## Tools

### `sme-panel` — the LCD

Owns the USB transport and the encoder, and nothing else. Pixels come in on stdin as raw
640×150 RGB24, so frame generation is somebody else's problem.

```sh
./sme-panel --pattern probe                  # built-in test pattern
./sme-panel --rgb24 frame.raw                # one frame from a file ('-' = stdin)
./sme-panel --stream                         # frames from stdin until EOF
./sme-panel --reset                          # USB-reset, recovers a desynced panel
./sme-panel --pattern bars --dry-run out.bin # encode to a file, never touch the device
```

| Flag | Meaning |
|---|---|
| `--kbps N` | byte-rate cap, default 48 kB/s (`0` = unlimited) |
| `--fps N` | additional frame-rate cap for `--stream` |
| `--no-slide` / `--slide` | control the slide-in transition on the first frame |
| `--no-skip` | send unchanged frames instead of dropping them |
| `--dry-run F` | write wire bytes to `F` instead of USB — no device or permissions needed |
| `-v` | per-frame payload size and timing |

Rate limiting is by **bytes, not frames**, because payload size swings by two orders of
magnitude with content. §3.8 of the protocol reference explains why politeness matters: this
is a full-speed device, and saturating it can starve other USB devices on the same
controller — including, on a laptop, the keyboard.

### `sme-hid` — configuration, motion, buttons

```sh
./sme-hid info                # identity and every readable feature report
./sme-hid init                # the base configuration sequence (§4.4)
./sme-hid brightness 0..100   # LCD brightness
./sme-hid led on|off          # the blue status LED
./sme-hid monitor             # decoded motion, buttons and scan codes
./sme-hid monitor --raw       # undecoded hex, for protocol work
./sme-hid sensors --watch     # live raw sensor reports 0x09/0x0A
./sme-hid descriptor          # the HID report descriptor
```

`monitor` decodes all three input reports, including report `0x1C` — which is the **only**
way the Enterprise reports about a third of its keys (§2.3). It survives an unplug/replug
by rescanning sysfs, since the hidraw node number is not stable across re-enumeration.

The write-only feature reports `0x05`, `0x07`, `0x0B` and `0x19` are deliberately not
exposed. §4.1 warns they may touch factory calibration.

### `sme-render.py` — frame source

Writes RGB24 frames to stdout for `sme-panel` to consume.

```sh
./sme-render.py text "hello" | ./sme-panel --rgb24 -
./sme-render.py clock        | ./sme-panel --stream
./sme-render.py demo         | ./sme-panel --stream --kbps 40
./sme-render.py image pic.png --cover | ./sme-panel --rgb24 -
./sme-render.py mirror --region "0,0 1920x480" | ./sme-panel --stream
```

Compression, and therefore frame rate, is dominated by image entropy. Flat colour and hard
edges are cheap; photographs and smooth gradients are not.

### `sme-keymap.py` — name the extended keys

Prompts for one key at a time **on the device's own LCD** and records the report `0x1C`
code it produces. This exists to close the open question in §2.5: the keys outside the
31-bit map have stable, distinct codes but no established names.

```sh
./sme-keymap.py                    # the suspected extended keys
./sme-keymap.py --all              # plus known in-map keys as a control group
./sme-keymap.py Tab Space Enter    # specific keys
```

Writes `extended-keys.json`.

### `verify-encoder.py` — offline wire-format check

The firmware silently discards a dynamic-Huffman frame — no error, no stall, the image just
never appears. An encoder fault is therefore invisible on the device, so it is checked on
the host instead:

```sh
./sme-panel --pattern probe --dry-run f.bin
./verify-encoder.py f.bin preview.png
```

It walks every frame in a capture and asserts the header constants, the declared payload
length, that the first deflate block is stored or fixed (**never** dynamic), that the
payload inflates to exactly 192512 bytes, that the big-endian Adler-32 trailer matches, and
that the slide-in bit `0x04` is set on the first frame only. Optionally decodes the
framebuffer back to a PNG so the pixels can be eyeballed without hardware.

This runs with no device and no permissions, which is the point — a partial write desyncs
the panel until it is physically replugged (§3.7), so the encoder is proven before anything
reaches the wire.

## Parity with `crates/spacemouse`

Checked capability-for-capability before treating these C tools as legacy. Everything
below is confirmed to have a Rust equivalent unless listed under "Not yet ported":

| C tool | Flag/subcommand | `smctl` equivalent |
|---|---|---|
| `sme-panel` | `--rgb24 FILE\|-` | `smctl stream` (pipe one frame, then close stdin) |
| `sme-panel` | `--stream` | `smctl stream` |
| `sme-panel` | `--reset` | `smctl reset` |
| `sme-panel` | `--pattern black\|white` | `smctl fill 0,0,0` / `smctl fill 255,255,255` |
| `sme-hid` | `info` | `smctl info` (narrower — see below) |
| `sme-hid` | `init` | `smctl init` |
| `sme-hid` | `brightness N` | `smctl brightness N` |
| `sme-hid` | `led on\|off` | `smctl led 1\|0` (`smctl led` takes the raw 2-bit mask, `0..=3`) |
| `sme-hid` | `monitor` | `smctl monitor` |

### Not yet ported

- **`sme-panel --pattern probe\|bars\|grid`** — the built-in synthetic test patterns.
  `smctl` only has `fill` (one solid colour); reproducing these needs a raw RGB24 frame
  generated externally (e.g. with `sme-render.py`) and piped into `smctl stream`.
- **`sme-panel --fps N`** — an additional frame-rate cap layered on top of the byte-rate
  cap. `smctl stream --kbps` only limits by bytes/sec.
- **`sme-panel --no-slide` / `--slide`** — manual control over the slide-in transition.
  The Rust `Display` always sets it on the first frame after opening (or after a
  reconnect) and never after that, with no CLI override either way.
- **`sme-panel --no-skip`**, and its default (dropping a frame identical to the last one
  sent) — the Rust `Display::send` has no unchanged-frame diffing at all; every frame
  handed to `smctl stream` goes out over the wire regardless of content.
- **`sme-panel --dry-run FILE`** — encode a frame to a file without opening the device.
  The Rust encoder (`spacemouse::display::encode_frame`) is exercised directly by unit
  tests instead of through a CLI flag.
- **`sme-hid splash`** — set the splash-screen feature flag (report `0x0F`). Not exposed
  by `spacemouse::Config`.
- **`sme-hid monitor --raw`** — undecoded hex dump of input reports, for protocol work.
  `smctl monitor` only prints decoded events.
- **`sme-hid sensors --watch`** — continuous polling of the live sensor reports.
  `smctl info` reads reports `0x09`/`0x0A` once; there is no continuous-watch mode.
- **`sme-hid descriptor`** — dump the raw HID report descriptor. No `smctl` equivalent.
- **`sme-hid info`'s wider report dump** — the C tool prints all eight readable feature
  reports (`0x06`, `0x08`, `0x09`, `0x0A`, `0x13`, `0x14`, `0x15`, `0x1A`); `smctl info`
  prints only identity (`0x08`) and the two live sensor reports. The other four are
  reachable from Rust via `spacemouse::raw` under the `raw-reports` feature, but that is
  a library API today, not something `smctl info` surfaces.

`sme-render.py`, `sme-keymap.py` and `verify-encoder.py` are unaffected by any of this —
they are frame sources and offline test tooling, not device access, and stay useful no
matter which client drives the device.

## Notes from bring-up

- **`0x2EE00` is not 192512.** It is 192000. The framebuffer length is 192512 (`0x2F000`);
  the hex constant was wrong in the protocol reference and in the C# tools, and is now
  corrected in both. The decimal was always right, which is why the Windows tools worked.
- A solid-colour frame encodes to **1222 bytes** here, matching the figure measured on the
  Windows encoder exactly — a useful check that a new `Z_FIXED` implementation is correct.
- Reports `0x14` and `0x15` do **not** read back as `fc ff 07 1c` / `64` on a host that has
  never run 3Dconnexion software. Their power-on values are `00 00 00 00` and `af`. See
  §4.4.
- Streaming was verified at ~10 fps under the default byte budget with no system stutter,
  and `SIGTERM` mid-stream drains the frame in flight rather than desyncing the panel.
