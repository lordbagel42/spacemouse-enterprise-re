# spacemouse

Rust driver for the 3Dconnexion SpaceMouse Enterprise (USB `256f:c633`) on Linux: the
640×150 LCD, the six-DoF motion data and buttons from the cap, and the on-device
configuration channel (brightness, status LED, base configuration).

Protocol reference: [`SpaceMouse-Enterprise-Protocol.md`](../../SpaceMouse-Enterprise-Protocol.md)
in the repository root. This crate is the Rust implementation of that protocol; the
original C tools in [`linux/`](../../linux/) remain as the verified reference
implementation — see [`linux/README.md`](../../linux/README.md) for the parity notes.

## udev rules

The device needs two separate udev rules installed, both in `linux/`:

- [`99-3dconnexion-spacemouse.rules`](../../linux/99-3dconnexion-spacemouse.rules) —
  grants the logged-in session access to `/dev/bus/usb/...` (the LCD, opened via
  `rusb`/libusb) and `/dev/hidraw*` (motion, buttons, configuration). Without it both
  device nodes are root-only.
- [`99-spacemouse-no-pointer.rules`](../../linux/99-spacemouse-no-pointer.rules) — out of
  the box the kernel also exposes this device as a tablet *and* a keyboard, so pushing the
  cap moves the mouse pointer and the buttons type. This rule tells libinput to ignore it.
  `/dev/hidraw*` is unaffected either way, so `spacemouse` itself works without it — this
  rule is about not fighting your desktop session while you use it.

Install both, then **replug the device** — libinput only reads the ignore property when a
device is added:

```sh
sudo install -m 0644 linux/99-3dconnexion-spacemouse.rules /etc/udev/rules.d/
sudo install -m 0644 linux/99-spacemouse-no-pointer.rules /etc/udev/rules.d/
sudo udevadm control --reload-rules && sudo udevadm trigger --subsystem-match=input
```

## Why `Z_FIXED` is mandatory

The display payload is raw DEFLATE data. The device firmware's inflate implementation
only understands **stored** and **fixed-Huffman** deflate blocks (`BTYPE` 0 and 1). A
**dynamic-Huffman** block (`BTYPE` 2) — which is exactly what a general-purpose deflate
implementation will pick for anything past a few bytes of non-trivial content, since it
usually compresses best — is discarded **silently**: no error is returned, the transfer
does not stall, the image simply never appears on the panel.

`crates/spacemouse` compresses every frame with zlib's `Z_FIXED` strategy
(`src/display/encode.rs`), which forces `deflate` to never emit a dynamic-Huffman block.
This is checked by a unit test (`first_deflate_block_is_never_dynamic_huffman`) that
inspects the `BTYPE` bits of the first block of every encoded frame — because a
regression here is otherwise invisible on the device, the only way to catch it is to
check the wire bytes on the host before they ever go out.

## The single-writer rule for the display

[`Display<T: Transport>`](src/display/panel.rs) owns the display's transport outright.
`Display::send` takes `&mut self`, so having two writers for one physical panel is a
compile-time borrow-check error, not a runtime race to reason about.

Each `send()` call encodes and writes exactly one frame as a single `Transport::write_all`
call over one contiguous buffer (header + payload), so there is no point at that API level
where a caller could observe a half-sent frame. But a large in-flight USB bulk transfer can
still fail partway through at the transport level, and once bytes are on the wire nothing
on the host can retract them. If that happens, `send()` **poisons** the `Display`: every
call after the failure returns `Error::Desynced` without touching the transport again,
rather than risking a second, differently-tagged header landing on top of a device that
may already be out of sync.

The only way out of a poisoned `Display` is [`Display::reset()`](src/display/panel.rs),
which delegates to the transport's `reset()` — on USB, a port reset and re-enumeration,
the only thing that actually recovers a desynced panel — and only clears the poison flag
if that succeeds. A failed recovery must not look like a successful one, so a failed
`reset()` leaves the `Display` poisoned and propagates its error.

```rust
use spacemouse::display::{Display, Framebuffer, UsbTransport};
use spacemouse::{Error, PANEL_H, PANEL_W};

fn main() -> Result<(), Error> {
    let mut fb = Framebuffer::new();
    for y in 0..PANEL_H as u16 {
        for x in 0..PANEL_W as u16 {
            fb.put_px(x, y, 0, 40, 80); // solid dark teal
        }
    }

    let mut display = Display::new(UsbTransport::open()?);
    display.send(&fb)?;
    Ok(())
}
```

If `send()` ever returns `Error::Desynced`, call `display.reset()` before sending again.

## `raw-reports` feature

Behind the (default-off) `raw-reports` Cargo feature, [`spacemouse::raw`](src/raw.rs)
exposes direct, unmediated access to every HID feature/output report — including the four
that have no other *method* reaching them on `Config`: `0x05`, `0x07`, `0x0B` and `0x19`.
Getting a handle to that access requires constructing a
[`RiskAcknowledged`](src/raw.rs) token by its full name
(`RiskAcknowledged::i_understand_this_may_permanently_alter_the_device()`), so the risk
has to be named, not merely opted into by enabling a feature flag.

**This is an intent barrier on `Config`'s high-level API, not a capability boundary.**
It cannot be, short of making the [`HidTransport`](src/hid.rs) trait or its methods
non-public, which is a bigger change than this gate is trying to be. (Sealing the trait
would not do it: sealing only stops external *implementations*, not calls to it, and
both the trait and the implementor below are `pub`.) A caller holding a raw
`HidTransport` implementor —
for example [`HidRawDevice`](src/hid.rs), which is `pub` and not feature-gated — can call
`set_feature`/`write_output` directly with any report ID, on default features, with no
`RiskAcknowledged` token in the way. The feature flag and the token exist so that going
through `Config`'s intended surface to reach these reports is a deliberate, greppable act
— `raw-reports` and `i_understand_this_may_permanently_alter_the_device` both show up in a
source search — not so that the reports are unreachable from the crate.

**Reports `0x05`, `0x07`, `0x0B` and `0x19` are write-only: the device never answers a
read for them.** Whatever effect a write to one of them has — and one of them is
suspected to trigger the sensor calibration routine the vendor's Windows application
exposes — it **cannot be undone from the host**, because there is nothing to read back
in order to know what it used to be. `RawAccess::snapshot()` and `RawAccess::restore()`
only round-trip the reports that are actually readable
(`READABLE_REPORTS` in `src/raw.rs`); a snapshot simply does not contain these four, and
`restore()` reports them back to the caller as `unrestorable` rather than silently
skipping them. There is no journal, no undo, and no "restore everything" for this subset
— treat any write to them as permanent.

## `smctl`

The crate ships a CLI binary, `smctl`:

| Subcommand | Does |
|---|---|
| `smctl fill R,G,B` | Fill the panel with a solid colour |
| `smctl stream [--kbps N]` | Stream raw 640×150 RGB24 frames from stdin until EOF, with automatic reconnect on a lost display |
| `smctl reset` | USB-reset the display, recovering a desynced panel |
| `smctl brightness LEVEL` | LCD brightness, `0..=100` |
| `smctl led MASK` | Status LED, a 2-bit mask (`0..=3`) — see the protocol reference §4.5 |
| `smctl init` | Apply the vendor's base configuration sequence |
| `smctl info` | Print device identity and the live raw sensor reports |
| `smctl monitor` | Decode and print motion, button and scan-code events until interrupted, with automatic reconnect on unplug |

## Testing

```sh
cargo test -p spacemouse
cargo test -p spacemouse --features raw-reports
cargo clippy -p spacemouse --all-targets --all-features -- -D warnings
```

A handful of tests are marked `#[ignore]` because they need the real device attached
(`cargo test -p spacemouse -- --ignored`). One of them writes a frame to the LCD; none of
them require a human to be touching the cap while they run.
