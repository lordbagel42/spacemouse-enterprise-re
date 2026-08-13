# SpaceMouse Enterprise tools (Windows)

Reference implementations of everything in `../SpaceMouse-Enterprise-Protocol.md`.
Build with `.\build.ps1` - uses the in-box .NET Framework compiler, nothing to install.

## Quick start

```powershell
.\build.ps1        # compile everything
.\panel.ps1        # start the panel with the correct 3DxWare handover
.\stop.ps1         # stop it SAFELY and give the LCD back to 3DxWare
.\recover.ps1      # if the panel ever shows permanent garbage
```

## Read this first: never force-kill the panel

The display stream is **stateful**. A 512-byte header declares a payload length, then
exactly that many payload bytes follow. If a writer is killed part-way through a payload,
the device keeps waiting for the missing bytes and then reads the next frame's header as
pixel data. The panel shows **permanent noise** and never recovers on its own.

Stop the panel with `.\stop.ps1`, `Esc`, or the window close button. Never
`Stop-Process -Force` while it is streaming.

If it does happen, run `.\recover.ps1`. Recovery requires the device to **re-enumerate**:
replug it, or `pnputil /restart-device "<instance-id>"` from an elevated prompt. Pipe
resets, throwaway frames, `IOCTL_USB_HUB_CYCLE_PORT` and `CM_Query_And_Remove_SubTree`
were all tried on this hardware and none of them clear it. Verify with
`.\SmeDisplay.exe bars`.

## Coexisting with 3DxWare

WinUSB access to the vendor interface is **exclusive, first-come-first-served**, and a
healthy `3DxService` claims it for its own LCD rendering. So:

- While `3DxService` is running you **cannot** open the interface - you get
  `CreateFile failed 5` (access denied).
- If you simply stop `3DxService`, the puck **stops controlling applications entirely**,
  because 3DxWare is what feeds motion to Onshape, Fusion, the Trainer and so on.

**The order matters.** `panel.ps1` does it correctly:

```
1. stop 3DxService          (releases the LCD interface)
2. start SmePanel           (claims it)
3. start 3DxService again    (no LCD, but motion / buttons / app integration work)
```

```powershell
.\panel.ps1                        # 30 fps, posterize 3
.\panel.ps1 --fps=20 --scale=0.5
.\panel.ps1 -NoDriver              # leave 3DxService stopped
```

Applications already open when `3DxService` restarted may need restarting to reconnect.
**For Onshape, reload the tab or restart the browser.**

> An earlier version of this file claimed the two coexist freely as long as our tool wins
> the race. That was **wrong** - it was inferred from `3DxService` merely being running
> plus the Trainer partly working. Onshape showed that motion does not reliably reach apps
> unless `3DxService` is restarted after the handover.

For autostart at login point the shortcut at `panel.ps1`, not `SmePanel.exe`:

```powershell
$a = New-ScheduledTaskAction -Execute "powershell.exe" -Argument "-WindowStyle Hidden -File `"$PWD\panel.ps1`""
Register-ScheduledTask -TaskName "SpaceMouse panel" -Action $a `
  -Trigger (New-ScheduledTaskTrigger -AtLogOn) -Settings (New-ScheduledTaskSettingsSet)
```

## Using the LCD as a display

### `SmePanel.exe` - pinnable 640x150 viewport

An always-on-top frame with a **transparent, click-through interior**. Whatever is on the
desktop under the frame goes to the panel at 1:1 pixels. The closest practical thing to a
real secondary monitor without a signed Indirect Display Driver.

```
SmePanel.exe [--fps=N] [--scale=F] [--posterize=0..3] [--brightness=0..100]
             [--dock=<title>] [--max-kbps=N]
```

- Drag by the title strip; arrow keys nudge (Shift = 1px). Position is remembered.
- Buttons: `-` fps `+` (live frame rate), `S-` `S+` (scale), `pong`, `dock`, `fit`,
  `Q` (posterize), `frz` (freeze), `wgt` (widget).
- Keys: `+`/`-` fps, `]`/`[` or PgUp/PgDn scale, `0` reset scale to 1:1, `P` Pong,
  `D` dock, `T` fit, `Q` quality, `F` freeze, `W` widget, `Esc` quit.

**Scale.** In viewport mode the frame *resizes* to cover `640/scale x 150/scale` of the
desktop, and that whole region maps onto the panel. `1x` is exactly 1:1 and sharpest (no
resampling); `0.5x` makes the frame 1280x300 and shows twice as much desktop, smaller;
`2x` makes it 320x75 and magnifies. Steps run 0.25x to 4x. When a window is docked the
frame is not covering the source, so scale acts as a zoom on the window instead. The title
strip never shrinks below the width its buttons need, so controls stay reachable even at
4x where the viewport is only 160x38.

**Docking a window.** Click `dock` (turns orange, reads `pick...`), then click or alt-tab
to the window you want. It is captured with `PrintWindow(PW_RENDERFULLCONTENT)`, so it
keeps streaming **even when completely covered by other windows** - you can dock a window
and then work on top of it. `fit` cycles letterbox / width / stretch / native.

GPU-rendered windows (games, some GL/D3D apps) come back black from `PrintWindow`; the
panel detects that and falls back to grabbing that screen region, which works as long as
the window is visible. So a game will mirror and scale, but only while it is not covered,
and not in fullscreen-exclusive mode - use windowed or borderless.

**Pong button.** `pong` hands the panel over to `SmePong.exe` and takes it back when Pong
exits, because the vendor interface cannot be held by both at once. The button turns red
and reads `stop` while Pong is running.

### `SmeMirror.exe` - headless streamer

```
SmeMirror.exe --cursor --cursor-overlay      # magnifier strip that follows the mouse
SmeMirror.exe --widget                       # clock / CPU / RAM / battery dashboard
SmeMirror.exe --window=Notepad               # mirror a window, even when fully covered
SmeMirror.exe --region=0,0,1920,450 --fit=stretch
SmeMirror.exe --help                         # all options
```

`--fit=` `letterbox` | `width` | `stretch` | `native`.

### `SmePong.exe` - Pong, played with the puck

```
SmePong.exe --fps=30 --brightness=75 [--axis=y] [--difficulty=0..1]
```

Push the cap up/down to move the left paddle (default axis Y: push away / pull toward
you). Reads live HID report `0x01`. Flat graphics compress to ~2 kB, so this holds a solid
**29.7 fps against a 30 fps target**.

## Frame rate - what is actually achievable

`--fps=N` is the only limiter by default (`--max-kbps` is opt-in). Measured:

| Content | Payload | Achieved |
|---|---|---|
| Pong / flat graphics | ~2 kB | **29.7 fps** (30 target), 32.7 uncapped |
| Status widget | ~3 kB | ~30 fps |
| Desktop mirror, `--posterize=3` | ~7 kB | **17.2 fps** |
| Desktop mirror, `--posterize=0` | ~19 kB | **8.2 fps** |

The wall is the device: `frame_ms = 13.3 + payload / 270 kB/s`. **Payload size is the only
thing that matters**, so 30 fps needs <= ~5 kB/frame. Flat synthetic content clears that
easily; full-detail 1:1 desktop content does not, and ~17 fps is close to its ceiling.

Three things got the frame rate up, in order of impact:

1. **Timer resolution.** Windows' default is 15.625 ms, so `Thread.Sleep(1)` in a polling
   pipeline really sleeps ~15 ms, silently capping everything at ~21 fps no matter how
   fast the work is. `Streamer` calls `timeBeginPeriod(1)` and uses event handoff instead
   of polling sleeps. This alone took Pong from 21.5 to 29.7 fps.
2. **Posterization** (`--posterize=0..3`). Discards low bits per channel after 565
   quantisation. Antialiased text and gradients produce dozens of near-identical shades,
   and fixed-Huffman deflate must spend 8-9 bits on each literal; collapsing them into
   flat runs shrank desktop payloads from **19 kB to 6 kB (33x compression)**. Biggest
   single lever.
3. **Pipelining.** Encode (~5-11 ms) runs on its own thread so it overlaps the USB write
   instead of adding to it. Plus caching GDI objects and reusing framebuffers - building
   fonts and brushes per frame cost ~30 ms/frame in the first version of Pong.

Scanline-distance LZ77 candidates were also tried, on the theory that UI content repeats
vertically. They gave **no size benefit** (19116 B either way), only a ~25% encode speedup
by making the cheap-reject fire sooner. Kept for the CPU win, not the ratio.

Measure without touching USB:

```
SmeBench.exe screen 200 300 640 150     # a screen region, all encoder variants
SmeBench.exe widget                     # the dashboard
```

### Bandwidth warning

This is a full-speed USB device, and on this machine it shares an xHCI controller with the
internal keyboard. Streaming at ~110 kB/s made the whole system stutter, keystrokes
included; ~30 kB/s was completely clean. Note **30 fps of desktop content is ~130 kB/s**
and will provoke it. Check whether you share a controller:

```powershell
Get-PnpDevice -PresentOnly | Where-Object { $_.InstanceId -like "USB\VID_256F&PID_C633*" } |
  ForEach-Object { (Get-PnpDeviceProperty -InstanceId $_.InstanceId `
      -KeyName DEVPKEY_Device_LocationPaths).Data | Where-Object { $_ -like "PCIROOT*" } }
```

If the SpaceMouse is on a different controller from your input devices, run as fast as you
like. Otherwise add `--max-kbps=48`, or accept the lower frame rate.

## Other tools

| Tool | Purpose |
|---|---|
| `SmeDisplay.exe` | still images, colour bars, GIF playback, throughput benchmark |
| `HidInfo.exe` | HID enumeration, live report capture, feature/output reports |
| `HubDesc.exe` | unfiltered USB descriptors from the parent hub; `reset` attempts a device reset |
| `SmeBench.exe` | offline encoder benchmark, no USB |
| `mo.py` | Mach-O + Objective-C class-dump and disassembler (run under WSL) |
| `odc_extract.py` | extracts ODC-format cpio from macOS `.pkg` payloads |

```
HidInfo.exe list                      # report structure + capabilities
HidInfo.exe read 60 buttons           # live button reports, decoded
HidInfo.exe probe                     # sweep readable feature reports
HidInfo.exe setfeature 0 1132         # LCD brightness -> 50
HidInfo.exe output 0 0401             # LED on
SmeDisplay.exe bars                   # colour bars
SmeDisplay.exe gif chip.gif 4         # play a GIF
SmeDisplay.exe bench 120              # measure per-frame cost
```

## Source layout

`DeflateFixed.cs` is the interesting one: a fixed-Huffman DEFLATE encoder with LZ77 and
lazy matching, needed because **the panel firmware rejects dynamic-Huffman blocks**. It
self-checks by round-tripping through .NET's inflater when `SME_VERIFY=1`; `SME_CHAIN`
sets the match-chain length.

`SmeStream.cs` is the pipelined pump (encode thread + write thread, newest-frame-wins).
`SmeDisplay.cs` owns the framebuffer conversion, fit modes and posterization.

Two toolchain notes:

- `csc.exe` here is C# 5 era: no `out var`, no `??`, no null-conditional. Keep it plain.
- Keep these sources **ASCII**. Round-tripping them through PowerShell mangled non-ASCII
  characters twice during development.
