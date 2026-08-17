# SpaceMouse Enterprise Linux SDK — design

**Date:** 2026-08-14
**Status:** approved, ready for implementation planning
**Scope of this spec:** the overall architecture, and **project 1 (the SDK core crate)** in
implementable detail. Projects 2–4 are described only far enough to keep project 1's
interfaces honest; each gets its own spec.

## Goal

A Linux stack that gives the SpaceMouse Enterprise (`256f:c633`) full functionality —
the 640×150 LCD, six-axis motion, all buttons including the ones the kernel drops, and
on-device configuration — and makes existing applications work through it. Blender is the
first target application.

Protocol reference: [`SpaceMouse-Enterprise-Protocol.md`](../../../SpaceMouse-Enterprise-Protocol.md).
A working C implementation of the device layer exists in [`linux/`](../../../linux/) and is
verified on hardware; project 1 is a port of it, not a fresh design.

## Key finding that shapes the design

Blender does **not** use 3Dconnexion's SDK on Linux. Its binary statically links `libspnav`
and contains exactly one transport string, `/var/run/spnav.sock`. Driving Blender therefore
means **serving the open spnav protocol**, not reproducing 3Dconnexion's proprietary API.
The same is true of FreeCAD and most Linux CAD software.

Two consequences:

- Replicating 3Dconnexion's API surface would be effort spent on an interface Blender never
  calls. It is explicitly out of scope unless a target application is found that needs it.
- `spacenavd` also wants `/var/run/spnav.sock`. Our daemon replaces it rather than
  cooperating with it, and must detect and refuse to fight it.

`spacenavd` reads evdev, where the extended keys are lost — the kernel was observed
rejecting a usage (`Invalid code 65791 type 1`), and the extended keys arrive only in HID
report `0x1C`. Owning the device through hidraw is what keeps those keys.

## Architecture

Three processes, split on a privilege boundary.

| Process | Runs as | Owns |
|---|---|---|
| `smoused` | root, systemd system unit | the USB device; `/var/run/spnav.sock`; a control socket at `/run/smoused.sock` |
| `smouse-session` | the desktop user | focus tracking, LCD content, per-application profiles |
| clients | anyone | Blender and friends via spnav; Python via the control socket |

(`/var/run` is a symlink to `/run` on any systemd system; the spec uses `/var/run/spnav.sock`
because that is the literal string compiled into Blender, and `/run/smoused.sock` for our own
socket because it is the modern spelling. They resolve to the same directory.)

The split is forced by two facts pulling in opposite directions: `/var/run/spnav.sock` requires
root to create, while focus tracking requires the user's Wayland/X11 session and session
bus. It also matches how PipeWire and the desktop portals divide the same problem.

**Exactly one process may write to the display.** The frame stream is stateful — a payload
abandoned part-way desyncs the panel until re-enumeration (protocol §3.7). `smoused` is
that process; everything else sends it content.

### Focus tracking is pluggable

`smouse-session` probes backends at startup and uses the first that works. No
desktop-specific code exists outside this trait, and `smoused` never learns that a
compositor exists.

| Backend | Covers |
|---|---|
| `ext-foreign-toplevel-list-v1` | the current Wayland standard: KWin, Hyprland, Sway, niri |
| `wlr-foreign-toplevel-management-v1` | wlroots compositors |
| Hyprland `.socket2.sock` | Hyprland; richest data, verified working on the dev machine |
| i3/Sway IPC | Sway, i3 |
| `org.gnome.Shell.Introspect` | GNOME; its only viable option, and an unstable API |
| X11 `_NET_ACTIVE_WINDOW` + `WM_CLASS` | any X11 session, any DE |
| null | everything else — profiles fall back to a static default |

Degrading to the null backend must be non-fatal: the device keeps working, the LCD shows
the default profile.

## Project 1 — the `spacemouse` core crate

A library plus one CLI binary. No daemon, no sockets, no desktop integration. It supersedes
the C tools in `linux/`, which stay until it reaches parity.

### Module layout

```
spacemouse/
  src/
    lib.rs            re-exports; SpaceMouse facade
    error.rs          Error enum
    device.rs         discovery: USB handle + hidraw node; replug-aware reopen
    display/
      mod.rs          Display
      framebuffer.rs  Framebuffer
      encode.rs       Z_FIXED deflate + the 512-byte header
      transport.rs    Transport trait; UsbTransport, CaptureTransport
    input/
      mod.rs          Event, EventStream
      report.rs       decode reports 0x01, 0x03, 0x1C, 0x1D
      buttons.rs      HID usage ↔ V3DK index ↔ name
    config.rs         brightness, LED mask, base sequence, identity, raw sensors
    raw.rs            unidentified reports; cargo feature "raw-reports"
  src/bin/smctl.rs    CLI
```

### Public API

```rust
pub struct SpaceMouse { /* display + input + config */ }

impl SpaceMouse {
    pub fn open() -> Result<Self>;
    pub fn open_display_only() -> Result<Self>;
    pub fn open_input_only() -> Result<Self>;
    pub fn display(&mut self) -> &mut Display;
    pub fn config(&mut self) -> &mut Config;
    pub fn events(&mut self) -> &mut EventStream;
}

pub struct Framebuffer { /* 192 512 bytes */ }

impl Framebuffer {
    pub fn new() -> Self;                                  // zeroed
    pub fn from_rgb24(&mut self, rgb: &[u8]) -> Result<()>; // 640*150*3 bytes
    pub fn put_px(&mut self, x: u16, y: u16, r: u8, g: u8, b: u8);
    pub fn as_bytes(&self) -> &[u8];
}

pub struct Display { /* transport + first-frame state + rate limiter */ }

impl Display {
    pub fn send(&mut self, fb: &Framebuffer) -> Result<()>;
    pub fn reset(&mut self) -> Result<()>;                 // USB reset; recovers a desync
    pub fn set_rate_limit(&mut self, bytes_per_sec: Option<u32>);
}

#[non_exhaustive]
pub enum Event {
    Motion { x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16 },
    Button { usage: u8, v3dk: u8, name: Option<&'static str>, pressed: bool },
    ScanCode { code: u16, extended: bool },
    Disconnected,
    Reconnected,
}

pub struct EventStream { /* hidraw fd + previous button mask */ }

impl EventStream {
    pub fn next(&mut self) -> Result<Event>;                       // blocking
    pub fn next_timeout(&mut self, d: Duration) -> Result<Option<Event>>;
}

pub struct Config { /* hidraw fd */ }

impl Config {
    pub fn set_brightness(&mut self, level: u8) -> Result<()>;     // 0..=100
    pub fn set_led(&mut self, mask: u8) -> Result<()>;             // bits 0..=1
    pub fn apply_base_configuration(&mut self) -> Result<()>;      // §4.4
    pub fn identity(&mut self) -> Result<[u8; 7]>;
    pub fn raw_sensors(&mut self) -> Result<([u8; 7], [u8; 7])>;
}
```

### Invariants the types must enforce

- `Display::send` takes `&mut self`, so single-writer is a borrow-check error rather than a
  convention.
- There is **no public API that writes a partial frame.** `send` performs both bulk
  transfers or returns an error; the header and payload are never separable by a caller.
- `Drop for Display` must not abort a transfer in flight. Signal handling belongs in
  binaries, never in the library.
- `set_brightness` rejects `>100` rather than clamping — out-of-range is a caller bug.
- The unidentified reports are reachable only through the separate `raw` API below, never
  from `Config`. Nothing in the safe API can write them by accident.

### Raw device access

Every report on the device is reachable, including the unidentified ones. Protocol §4.1
lists `0x05`, `0x07`, `0x0B` and `0x19` as write-only with unknown effect, and one of them
is suspected to be the sensor calibration the 3Dconnexion Windows application can trigger.
Investigating that requires writing them.

The risk is asymmetric and worth stating in the API rather than only in prose: `0x14` and
`0x15` are read/write and therefore restorable, but the four write-only reports cannot be
read back, so a change to them **cannot be undone from the host**. The design does not
prevent the experiment; it makes it recoverable where recovery is possible and reproducible
where it is not.

Gated behind the non-default cargo feature `raw-reports`, in its own module:

```rust
/// Proof the caller has read the risk. Constructible only by naming it.
pub struct RiskAcknowledged(());

impl RiskAcknowledged {
    /// Reports 0x05, 0x07, 0x0B and 0x19 are write-only and unidentified. One may
    /// trigger sensor calibration; any may alter factory calibration irreversibly.
    /// Write-only reports cannot be read back, so there is no restore path.
    pub fn i_understand_this_may_permanently_alter_the_device() -> Self;
}

impl Config {
    pub fn raw(&mut self, ack: RiskAcknowledged) -> RawAccess<'_>;
}

impl RawAccess<'_> {
    pub fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>>;
    pub fn set_feature(&mut self, id: u8, data: &[u8]) -> Result<()>;
    pub fn send_output(&mut self, id: u8, data: &[u8]) -> Result<()>;

    /// Every readable report, for use as a before/after reference point.
    pub fn snapshot(&mut self) -> Result<Snapshot>;
    /// Restores only the read/write reports (0x14, 0x15). Reports it cannot
    /// verify are listed in the returned report rather than silently skipped.
    pub fn restore(&mut self, s: &Snapshot) -> Result<RestoreReport>;
}
```

Three safeguards, none of which block the experiment:

1. **Automatic snapshots.** Every `set_feature`/`send_output` through `RawAccess` captures
   a snapshot of all readable reports before and after, and appends both to
   `$XDG_STATE_HOME/spacemouse/raw-writes.jsonl` with a timestamp. A session that changes
   the device leaves a record of exactly what was written and what moved.
2. **Calibration is measurable.** Reports `0x09` and `0x0A` are live raw sensor values. If
   a write triggers calibration, the resting values shift — so the snapshot diff is
   evidence, not inference. The CLI surfaces this directly.
3. **One report per invocation.** The CLI writes a single report per command and refuses
   ranges or sweeps. Discovering which report does what requires attribution, and a fuzz
   loop destroys attribution even when it happens to work.

The suggested procedure, which the CLI supports directly: snapshot with the cap untouched,
sample `0x09`/`0x0A` several times to establish resting spread, write one candidate report,
re-sample, and diff. A calibration trigger should show as a shift in the resting values
that persists across a replug.

### The encoder

`Z_FIXED` is mandatory: the firmware's inflate implements only stored and fixed-Huffman
blocks, and a dynamic-Huffman frame is discarded with no error and no stall.

Neither `flate2` nor `miniz_oxide` exposes the strategy parameter in its safe API. The
implementation therefore binds `libz-sys` and calls `deflateInit2_` directly with
`Z_FIXED`, which is byte-identical to the path already verified on hardware.

The encoder sits behind a trait so that `tools/DeflateFixed.cs` — a hand-rolled
fixed-Huffman encoder already in this repository — can be ported later to make the crate
pure Rust. That port is **out of scope for project 1**; the trait exists so it does not
require an API change.

### Testing

`Transport` is a trait with two implementations:

- `UsbTransport` — real bulk writes, resuming after a timeout rather than restarting or
  abandoning, because a short transfer is what desyncs the device.
- `CaptureTransport` — collects the wire bytes in memory.

`CaptureTransport` makes the entire encoder testable with no hardware and no permissions.
Every assertion currently in `linux/verify-encoder.py` becomes a unit test:

1. header byte 0 is `0x15` on the first frame and `0x11` on every frame after — the
   constant-wipe bug cannot regress
2. header byte 1 is `0x0f`; bytes 6–10 zero; the `0x013F`/`0x00EF`/`0x0f` constants at
   offsets 11–15; bytes 16–511 zero
3. the declared payload length equals the bytes that follow
4. the first deflate block is stored or fixed, **never** dynamic
5. the payload inflates to exactly 192 512 bytes
6. the big-endian Adler-32 trailer matches the uncompressed framebuffer
7. the 512 bytes after the pixel data are zero

Plus two golden tests:

- a solid black frame encodes to **exactly 1222 bytes**, matching both the C# reference
  implementation and the C implementation in `linux/`
- a known RGB24 input round-trips through `Framebuffer` to the expected BGR565 bytes,
  pinning channel order (blue in the high bits) and the 1280-byte row stride

Hardware tests live behind a `--ignored` flag so CI runs without a device.

### CLI

`smctl` reaches parity with `sme-panel` and `sme-hid` combined:

```
smctl display pattern <probe|bars|grid|black|white>
smctl display rgb24 <FILE|->        [--kbps N] [--no-slide]
smctl display stream                [--kbps N] [--fps N]
smctl display capture <FILE>        encode without touching the device
smctl display reset
smctl brightness <0-100>
smctl led <0-3|on|off>
smctl init
smctl info
smctl monitor [--raw]
smctl sensors [--watch]
```

Raw access, built only with `--features raw-reports`:

```
smctl raw snapshot [-o FILE]           every readable report, with a resting-sensor sample
smctl raw diff FILE                    re-read and diff against a snapshot
smctl raw get <ID> <LEN>
smctl raw set <ID> <HEX...> --i-understand-the-risk
smctl raw restore FILE                 read/write reports only; names what it could not restore
smctl raw calibration-probe <ID> [VALUE] --i-understand-the-risk
```

`calibration-probe` runs the documented procedure end to end: sample the resting sensor
values, write one report, re-sample, and print the diff with a verdict on whether the
resting point moved. Without `--i-understand-the-risk` every writing subcommand prints what
it would do and exits non-zero.

`display stream` and `monitor` must survive a replug by rescanning, since the hidraw node
number is not stable across re-enumeration, and must finish the frame in flight on
`SIGINT`/`SIGTERM` rather than exiting from the handler.

### Definition of done

- every test above passes with no hardware attached
- `smctl` drives the panel, reads motion, reports all six `0x1C` rollover slots, and sets
  brightness and both LED bits on real hardware
- a replug during `display stream` and during `monitor` is recovered from, not fatal
- `SIGTERM` mid-stream leaves the panel usable
- with `--features raw-reports`, `smctl raw snapshot` and `diff` round-trip, writing
  subcommands refuse to act without `--i-understand-the-risk`, and every write is journalled
  with before/after snapshots. `Config` provides no *method* that reaches the unidentified
  reports without a [`RiskAcknowledged`](crate::raw::RiskAcknowledged) token — enforced by a
  compile-fail doctest on `RiskAcknowledged` itself. This is an intent barrier on the
  high-level API, not a capability boundary: it is not, and cannot be without sealing
  `HidTransport`, a guarantee that no code in the process can reach those reports. A caller
  holding a raw `HidTransport` implementor (e.g. `HidRawDevice`) can call `set_feature`/
  `write_output` directly with any report ID, default features, no token. The feature flag
  and the token exist to make the dangerous path deliberate and greppable, not impossible.

## Projects 2–4 (sketch only)

**Project 2 — `smoused` + `smouse-session`.** The daemon owns the device and serves the
spnav protocol; the session agent does focus tracking, profiles and LCD content
(context-aware button labels and a live telemetry screen). Needs its own spec: the spnav
wire protocol, the control-socket protocol, the profile format, conflict handling with
`spacenavd`, and the LCD layout engine.

**Project 3 — `spacemouse-py`.** PyO3 bindings talking to `smoused`'s control socket, not
the hardware, so device ownership stays single. Risk to verify early: PyO3's support for
the system Python 3.14.

**Project 4 — Onshape.** A research spike, not a build task. 3Dconnexion's browser support
on Windows uses a local helper that browser-side JavaScript connects to; the details are
not documented in this repository. The spike determines whether that is reproducible on
Linux. If it cannot be settled from this host, the fallback is to capture the behaviour on
a Windows machine.

## Out of scope

- Reproducing 3Dconnexion's proprietary SDK API surface
- Importing 3Dconnexion's Windows/macOS profile XML (protocol §5 documents it; nothing
  needs it yet)
- Partial-rectangle LCD updates — protocol §3 lists this as unresolved and the evidence
  argues against the device supporting it
