# SpaceMouse Enterprise — reverse-engineered protocol and tools

Reverse engineering of the **3Dconnexion SpaceMouse Enterprise** (`256f:c633`), aimed at a
Linux client with full functionality — including the two things that were undocumented: the
**640×150 LCD** and the **on-device configuration channel**.

Everything marked ✅ in the protocol reference was confirmed on real hardware.

## Just want dark mode?

Build once, then run `SpaceMouseDarkMode.exe` and forget about it:

```powershell
cd tools
.\build.ps1
.\SpaceMouseDarkMode.exe
```

It lives in the notification area. It stops 3DxService, claims the LCD, starts 3DxService
again — in that order, which is the whole trick — and 3Dconnexion's driver carries on doing
motion, buttons and per-application profiles exactly as before. Right-click the tray icon
for themes, **Start with Windows**, and status.

To have it come back after a reboot, tick **Start with Windows** — or from a console:

```powershell
.\SpaceMouseDarkMode.exe --enable-autostart
.\SpaceMouseDarkMode.exe --autostart-status   # confirm it actually stuck
```

Two things worth knowing:

- **Applications open across the handover may need restarting to reconnect to the driver.
  For Onshape, reload the tab.** This is the single most common "my puck stopped working"
  report and it is not a fault.
- **Quit from the tray menu, and give it a moment.** The renderer is never force-stopped,
  because interrupting it part-way through a frame leaves the panel showing noise until the
  device is physically unplugged. Stopping normally takes ~150 ms but has taken 6.5 s under
  USB load, and the app waits rather than hurrying it.

Only the SpaceMouse Enterprise has an LCD, so only the Enterprise can use this. The app
says so plainly rather than failing oddly if the device, the driver or the renderer is
missing.

## Documents

| File | What it is |
|---|---|
| [SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md) | The protocol reference. Start here. |
| [Onshape-3DxWare-Protocol.md](Onshape-3DxWare-Protocol.md) | How a browser CAD app reaches the device: the local TLS WebSocket link, and how to reimplement it on Linux |
| [RUNBOOK.md](RUNBOOK.md) | Install, build, run and verify the shim on a real machine, step by step |
| [PLAN-display-shim.md](PLAN-display-shim.md) | Design for restyling the native 3Dconnexion LCD content (dark mode), and what was built |
| [3DxWare-Architecture.md](3DxWare-Architecture.md) | How 3Dconnexion's own software is built — processes, config layers, the four motion-delivery paths, the speed model, and why a naive Linux client jitters |
| [Rust-vs-3DxWare.md](Rust-vs-3DxWare.md) | Feature-by-feature comparison of the Rust core against native 3DxWare — what matches, what diverges on purpose, where Rust is better, and the honest gaps |
| [tools/README.md](tools/README.md) | The Windows tools: build, usage, measured performance |
| [harvest/3dxware-config/README.md](harvest/3dxware-config/README.md) | A verbatim copy of every 3DxWare config file on this machine, and how the driver layers them |
| [harvest/derived/keymap-spacemouse-enterprise.md](harvest/derived/keymap-spacemouse-enterprise.md) | Every key the Enterprise can report — all 40, not just the 12 programmable ones |
| [harvest/derived/lcd-bindings/](harvest/derived/lcd-bindings/) | What each key does, and what the LCD prints on it, for all 282 applications 3DxWare ships a profile for |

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
- **The extended scan codes are named in the driver's own config, not just guessable.**
  `Base.xml` lists every physical key of every device with its report ID, code and `V3DK`
  name, which settles 36/37/77/78/103/104/105/175/176 without pressing anything. The
  numbering is neither dense nor positional — keys 11 and 12 sit at 77–78 while keys 1–10
  sit at 13–22.
- **The Enterprise has 40 distinct keys, and 16 of them are long presses** that share a bit
  with the key above: Bottom, Left, Back, Roll−, ISO2 and the three Save-View keys have no
  switch of their own. The driver assigns long press to report `0x1D`, which never fires in
  practice, so the timing appears to be decided host-side.
- **The rotation lock is host-side, and it is reported in the field nobody expected.**
  Pressing **Rot** (`V3DK_ROTATE`) toggles `<PanZoom>` in `LCDCfg.xml` — *not* `<Rotation>`,
  which stays `true` forever. The driver consumes the press itself, sends nothing to the
  device, and simply stops passing the rotation axes to the application, so a Linux client
  has to implement the lock on its own. The lock is **global**, not per-application; where
  the flag reads `false` it is because no navigable application has focus. The neighbouring
  `<Rotation>` field is the *application's* current rotatability (navlib `view.rotatable`),
  not the user's setting.
- **The frame stream is stateful.** Killing a writer mid-payload desyncs the device
  permanently; only re-enumeration recovers it. Pipe resets and port-cycling do not.
- **It is a full-speed device**, and saturating it can starve other USB devices sharing the
  controller — on the test laptop, streaming at ~110 kB/s made the whole system stutter,
  keyboard included. That is almost certainly why 3Dconnexion caps its own driver at 2 fps.
- **Browser CAD reaches the device through a local TLS WebSocket** on `127.51.68.120`
  (the last three octets are ASCII `3`, `D`, `x`), speaking **WAMP v1**. The installer
  generates a CA on the machine and puts it in the Windows Trusted Root store, which is
  the whole reason the browser accepts a localhost certificate — and the crux of doing
  this on Linux without modifying the browser.

## Tools

Windows, C#, built with the in-box .NET Framework compiler — nothing to install.

```powershell
cd tools
.\build.ps1
.\SpaceMouseDarkMode.exe   # the tray app - what you actually want
.\shim.ps1                 # the same thing from a console, for development
.\panel.ps1                # or: use the LCD as a small secondary display
.\stop.ps1                 # stop safely and hand the LCD back to 3DxWare
```

`SpaceMouseDarkMode` (the tray app: does the handover itself and guarantees the renderer is
asked to stop rather than killed), `SmeShim` (the renderer — re-renders 3DxWare's own LCD
content in your theme, keeping motion and per-app profiles intact, and the one to use
directly when developing: `--dump-labels`, `--preview`),
`SmePanel` (pinnable viewport + window docking), `SmeMirror`
(desktop mirror, status widget), `SmePong` (Pong played with the puck), `SmeBench` (encoder
benchmark), `HidInfo` / `HubDesc` (HID and USB inspection). Measured frame rates and the
reasoning behind them are in [tools/README.md](tools/README.md).

`SmeShim`'s offline paths (`--preview`, `--dump-labels`) need neither the hardware nor
3DxWare — they run against the samples in `harvest/`, on Windows or on Linux under Mono.

## Repository layout

```
SpaceMouse-Enterprise-Protocol.md   protocol reference
PLAN-display-shim.md                dark-mode shim design
tools/                              C# tools + PowerShell launchers
harvest/                            captured config samples and assets (see note)
```

## Note on `harvest/`

`harvest/` contains files captured from an installed copy of 3Dconnexion's 3DxWare, kept so
that development can continue without the hardware attached:

- `3DxService.en-US.resources.dll` — 3Dconnexion's localized string table
- `images/` — 129 LCD glyph PNGs from the installation
- `LCDCfg.*.xml`, `*.profile.xml`, `3DxServiceState.sample.xml` — live config samples
- `icons/` — the full icon dump: 4181 icons from all three sources, with `INDEX.csv` and
  a browsable `INDEX.html`. Regenerate with `tools\dump-icons.ps1`.
- `3DconnexionJS-0.6.0.js` — 3Dconnexion's browser client, extracted from Onshape's own
  bundle. It is the authoritative reference for
  [Onshape-3DxWare-Protocol.md](Onshape-3DxWare-Protocol.md) and is under 3Dconnexion's
  SDK licence: read it to interoperate, do not vendor it.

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
