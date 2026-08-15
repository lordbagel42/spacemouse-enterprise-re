# Linux client

A working Linux client for the SpaceMouse Enterprise: the 640×150 LCD, the motion data
from the cap, the buttons, and the on-device configuration channel. Everything here was
verified on real hardware (Arch Linux 7.0.9, firmware `bcdDevice = 0x0442`).

The protocol itself is documented in
[../SpaceMouse-Enterprise-Protocol.md](../SpaceMouse-Enterprise-Protocol.md); this is the
implementation.

> Written in C to get the stack working. A Zig or Rust port is the intended next step —
> the transport, encoder and HID layers are kept separate to make that a clean swap.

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
