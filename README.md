# SpaceMouse Enterprise — reverse-engineered protocol and tools

Reverse engineering of the **3Dconnexion SpaceMouse Enterprise** (`256f:c633`), aimed at a
Linux client with full functionality — including the two things that were undocumented: the
**640×150 LCD** and the **on-device configuration channel**.

Everything marked ✅ in the protocol reference was confirmed on real hardware.

## Documents

| File | What it is |
|---|---|
| [SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md) | The protocol reference. Start here. |
| [crates/spacemouse/README.md](crates/spacemouse/README.md) | **The Rust client** — LCD, motion, buttons, configuration; supersedes the C tools below |
| [linux/README.md](linux/README.md) | The original Linux client (C + Python) — reference implementation, udev rules |
| [PLAN-display-shim.md](PLAN-display-shim.md) | Design for restyling the native 3Dconnexion LCD content (dark mode) |
| [tools/README.md](tools/README.md) | The Windows tools: build, usage, measured performance |

## Headline findings

- **The LCD is 640×150, BGR565** (blue in the high bits), driven over a vendor-specific
  bulk endpoint as a 512-byte header plus a **zlib-deflate** payload with its 2-byte header
  stripped.
- **The firmware's inflate only accepts stored and fixed-Huffman blocks.** Dynamic-Huffman
  frames are *silently discarded* — no error, no stall, the frame simply never appears.
  This is why 3Dconnexion's driver calls `deflateInit2_` with `Z_FIXED`.
- **Header byte 0 bit `0x04` is a slide-in transition.** Leave it set on every frame and
  the panel plays a wipe animation constantly.
- **Configuration is HID feature reports on vendor usage page `0xFF00`.** Brightness is
  report `0x11` on a 0–100 scale; the LED is output report `0x04`. The driver's startup
  sequence is three constant writes, which were read back off the device byte-for-byte.
- **Button numbering:** HID Button usage *n* maps to 3Dconnexion's `V3DK` index *n + 13*,
  verified at four independent anchor points. Buttons beyond the 31-bit map (Tab, Space,
  Enter, Delete, keys 11–12, the View keys) appear **only** in report `0x1C`.
- **The frame stream is stateful.** Killing a writer mid-payload desyncs the device
  permanently; only re-enumeration recovers it. Pipe resets and port-cycling do not.
- **It is a full-speed device**, and saturating it can starve other USB devices sharing the
  controller — on the test laptop, streaming at ~110 kB/s made the whole system stutter,
  keyboard included. That is almost certainly why 3Dconnexion caps its own driver at 2 fps.

## Tools

### Rust (`crates/spacemouse`)

The current client: LCD, cap and buttons, plus the on-device configuration channel, as a
library and a `smctl` CLI. See [crates/spacemouse/README.md](crates/spacemouse/README.md).

```sh
cargo build -p spacemouse --release
smctl init                                       # brightness, base configuration
smctl fill 0,40,80                               # solid colour on the LCD
smctl monitor                                    # motion, buttons, extended keys
```

Needs the same udev rules as the C tools below (`linux/99-3dconnexion-spacemouse.rules`,
`linux/99-spacemouse-no-pointer.rules`).

### Linux (C, reference implementation)

The original working client for the LCD, the cap and the buttons, kept as the verified
reference the Rust crate above was built against. Needs libusb-1.0, zlib and a C
compiler; see [linux/README.md](linux/README.md).

```sh
cd linux
make && make install-udev
./sme-hid init                                  # brightness, base configuration
./sme-render.py clock | ./sme-panel --stream    # drive the LCD
./sme-hid monitor                               # motion, buttons, extended keys
```

Note that on a stock desktop the kernel exports this device as a tablet *and* a keyboard,
so the cap moves the mouse pointer and the buttons type until you install
`linux/99-spacemouse-no-pointer.rules`.

### Windows

C#, built with the in-box .NET Framework compiler — nothing to install.

```powershell
cd tools
.\build.ps1
.\panel.ps1        # use the LCD as a small secondary display
.\stop.ps1         # stop safely and hand the LCD back to 3DxWare
```

`SmePanel` (pinnable viewport + window docking), `SmeMirror` (desktop mirror, status
widget), `SmePong` (Pong played with the puck), `SmeBench` (encoder benchmark),
`HidInfo` / `HubDesc` (HID and USB inspection). Measured frame rates and the reasoning
behind them are in [tools/README.md](tools/README.md).

## Repository layout

```
SpaceMouse-Enterprise-Protocol.md   protocol reference
PLAN-display-shim.md                dark-mode shim design
crates/spacemouse/                  Rust client — LCD, motion, buttons, configuration
linux/                              original Linux client (C + Python), udev rules
tools/                              C# tools + PowerShell launchers
harvest/                            captured config samples and assets (see note)
```

## Note on `harvest/`

`harvest/` contains files captured from an installed copy of 3Dconnexion's 3DxWare, kept so
that development can continue without the hardware attached:

- `3DxService.en-US.resources.dll` — 3Dconnexion's localized string table
- `images/` — 129 LCD glyph PNGs from the installation
- `LCDCfg.*.xml`, `*.profile.xml`, `3DxServiceState.sample.xml` — live config samples

**These are 3Dconnexion's copyrighted files, not ours.** They are here only as reference
material for interoperability. This repository is private for that reason — if you want to
publish it, delete `harvest/` first (or replace it with a script that extracts the same
files from a local 3DxWare installation). The protocol documentation and the tools are the
original work and carry no such restriction.

## Status

The protocol is documented and verified, and the tools work. Outstanding items are listed
at the end of the protocol reference — chiefly names for the extended-key scan codes in
report `0x1C`, the meaning of several write-only feature reports, and whether the panel
supports partial-rectangle updates.
