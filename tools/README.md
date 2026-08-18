# SpaceMouse Enterprise tools (Windows)

Reference implementations of everything in `../SpaceMouse-Enterprise-Protocol.md`.
Build with `.\build.ps1` - uses the in-box .NET Framework compiler, nothing to install.

Setting this up from scratch on a machine with the hardware attached? Follow
[../RUNBOOK.md](../RUNBOOK.md) instead - it is the same material as a step-by-step
procedure, with the failure modes and the verification checklist.

## Quick start

```powershell
.\build.ps1        # compile everything
.\shim.ps1         # dark-mode the native 3Dconnexion LCD content
.\panel.ps1        # or: use the LCD as a small secondary display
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

`shim.ps1` does the same three steps for `SmeShim.exe`. It cares about step 3 more than
`panel.ps1` does: the shim reads the `LCDCfg.xml` that 3DxService writes, so with
`-NoDriver` there is nothing keeping that file current and the panel will not follow
application focus.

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

## Restyling the native content: `SmeShim.exe`

Dark mode for the LCD, without giving up any of 3DxWare's own behaviour.

3DxService writes `LCDCfg.xml` - a live, structured description of what it wants on the
panel, rewritten whenever the focused application or the button map changes. `SmeShim`
watches that file, resolves each button slot to a label and an icon out of the active
application profile, and draws the panel itself in a theme you control. 3DxService keeps
doing motion, buttons, per-app profiles and application integration.

It is a **re-render, not a byte-level intercept**, so it is not pixel-identical to
3Dconnexion's own drawing. It shows the same information.

```powershell
.\shim.ps1                            # dark, the 12 function keys
.\shim.ps1 --theme=light
.\shim.ps1 --theme=native             # their colours, for A/B comparison
.\shim.ps1 --slots=all --cols=8       # every slot the device has, all 39
.\shim.ps1 --brightness=40 --fps=20
```

Colours and layout live in `theme.ini` next to the exe, so retuning needs no rebuild. Any
section name works as a theme (`--theme=amber` uses the `[amber]` example shipped in the
file). Editing `LCDCfg.xml` yourself does **not** work and this is why the tool exists -
3DxService deletes the file and regenerates it from internal state, so it is output only.

**Bandwidth is near zero.** A frame goes out only when something actually changes - an app
switch, a button press, a bank change - and then the stream stops. `--fps` only caps how
fast a burst of changes may redraw; `--refresh=30` resends every 30 s as insurance against
a lost frame. Nothing streams while you are just working.

### Working offline

Everything except the final USB write runs with no hardware and no 3DxWare installed,
against the samples in `../harvest`:

```powershell
.\SmeShim.exe --dump-labels  --lcdcfg=..\harvest\LCDCfg.sample.xml `
              --state=..\harvest\3DxServiceState.sample.xml `
              --profile=..\harvest\Onshape.profile.xml

.\SmeShim.exe --preview=out.png --slots=all --cols=8 --press=V3DK_6 `
              --lcdcfg=..\harvest\LCDCfg.sample.xml
```

`--preview` renders through the real BGR565 + posterize + fixed-Huffman path and decodes
the framebuffer back to a PNG, so what you see is exactly what the panel would show,
colour loss included. It also prints the payload size and the frame time that implies.

Measured on the harvested Onshape profile, posterize 1:

| View | Payload | Frame-time ceiling |
|---|---|---|
| `--slots=keys12` (default, 6x2) | ~5.9 kB | 28.8 fps |
| `--slots=all --cols=8` (39 slots, 8x5) | ~9.7 kB | 20.7 fps |
| `--theme=amber` (text only, 39 slots) | ~7.4 kB | 25.0 fps |

Irrelevant in practice, since frames are event-driven - but it is the same wall as
everything else here, and dropping icons or raising `--posterize` moves it.

### The mode indicator

The info line reads `Onshape | Part Studio`. That second part is the **button bank**, which
is how 3DxWare models an application's modes — Part Studio, Assembly, Drawing — and it is
what changes the button map underneath you. It is drawn in the accent colour next to the
application name, and it updates when the mode does.

It comes **only** from `3DxServiceState.xml`:

```xml
<AppInfo>
  <ApplicationName>Onshape</ApplicationName>
  <CurrentButtonBank>Assembly</CurrentButtonBank>
  <CurrentButtonBankInfo><ID>Assembly</ID><Name>Assembly</Name></CurrentButtonBankInfo>
</AppInfo>
```

Two details worth knowing. 3DxService reports the bank in two places that can disagree —
`DeviceTypeList` is the bank bound to the SpaceMouse, `AppStatusList` the per-application
one. The device-bound value is what matches the buttons, and it is the one read here. And
`CurrentButtonBankInfo/Name` is sometimes a raw `STR_*` token rather than a name, in which
case the bank ID is used instead.

`ShowBank` in `theme.ini` is `auto` (hide it when the bank is just `Default`, which is all
most applications ever have), `always`, or `never`. Check what will be drawn without
looking at the panel:

```powershell
.\SmeShim.exe --dump-labels
```

```
state       : app='Onshape' exe='3dxnlserver.exe' bank='Assembly' bankname='Assembly'
mode shown  : 'Assembly'
```

If that line says `(none - no bank reported)`, the state file was not found and the mode
cannot be shown — the labels will also be resolving from whatever bank the profile happens
to default to. `--dump-labels` says so explicitly when that happens.

### Label and icon resolution

`<V3DK>` in `LCDCfg.xml` gives the slot identity, not the label. Labels come from the
active application's profile, resolved in this order:

1. `ButtonActions/ButtonAction[ID=<action>]/Name` in the profile - **the real label
   source**, and for `AppCommand_*` entries it also carries a base64 PNG icon which the
   shim uses directly.
2. A built-in table for `Driver_*` and bank-switching actions.
3. `MacroTable` membership, in which case the macro ID is the label.
4. Prettifying the ActionID: `Macro_Onshape_Fit` -> `Fit`,
   `AppCommand_Part Studio-ruledSurface` -> `Ruled surface`.
5. For an unassigned slot, the V3DK's own name (`V3DK_ROLL_CW` -> `Roll CW`).

Icons fall back to the 129 glyph PNGs shipped with the driver, matched as
`<ActionID>.png` and then `V3DK_*.png` / `KB_*.png`. 29 of the 39 slots resolve to a glyph
this way. The dozen SVG-only driver glyphs are skipped - GDI+ cannot rasterise SVG.

`--dump-labels` prints the whole table, which profile each label came from, and which
icons failed to load. Use it first when something looks wrong.

### Press highlighting

Taken from HID directly rather than from the file: report `0x03` gives the 31-bit button
map, and report `0x1C` is the only place the Enterprise's extra keys appear at all. Codes
1-31 map to `V3DK` names via the documented `usage + 13` relationship. Codes above 31
(observed: 36, 37, 77, 78, 103, 104, 175, 176) have never been mapped to names, so:

```powershell
.\SmeShim.exe --learn-keys     # press each key once, note the code
```

then write the answers into the `[extended-keys]` section of `theme.ini`. Those keys then
highlight like all the others. This also settles an open question in the protocol
reference.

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

## SpaceMouseDarkMode.exe — the shim as an application

`SmeShim.exe` is the renderer. `SpaceMouseDarkMode.exe` is what you hand to someone who
just wants dark mode: a tray application that encodes the operating knowledge which was
previously spread across `shim.ps1`, `stop.ps1` and the runbook.

```powershell
.\SpaceMouseDarkMode.exe                     # run it; it goes to the notification area
.\SpaceMouseDarkMode.exe --stop              # ask a running renderer to stop, from a script
.\SpaceMouseDarkMode.exe --autostart-status  # is the Run entry there, and is it right?
.\SpaceMouseDarkMode.exe --enable-autostart  # same as the tray checkbox, but scriptable
.\SpaceMouseDarkMode.exe --disable-autostart
```

What it does that a script could not:

| | |
|---|---|
| **Handover** | Stops 3DxService, starts the renderer, restarts 3DxService — in that order, because WinUSB access to the vendor interface is exclusive and a healthy 3DxService holds it |
| **Graceful stop, always** | Tray quit, logoff and shutdown all route through the same signalled stop. There is **no `Kill()` on any path**. See below |
| **Watchdog** | If the renderer dies, the tray icon goes inactive, 3DxService is restarted so the puck keeps working, and you get a notification rather than a silently dead panel |
| **Preflight** | Checks for the device (`256F:C633` via the registry enumeration key), 3DxWare, and `SmeShim.exe` beside it, and explains which one is missing in a sentence |
| **Single instance** | A mutex, because a second copy would stop the driver, fail to claim the exclusive interface, and leave the first copy's panel frozen |
| **Themes / autostart** | Theme submenu built from the built-ins plus any extra `[section]` in `theme.ini`; autostart is an `HKCU\...\Run` value, so no admin and no scheduled task |

### Starting at login

The Run entry is `"...\SpaceMouseDarkMode.exe" --autostart`, and that flag matters.

3DxWare starts itself from **`HKLM\...\Run`** (`3DxService.exe -quiet`) while this starts
from **`HKCU`**, so at login the two are racing and neither order is guaranteed. Worse,
3DxService existing as a process is not the same as it having finished claiming the device,
and the SpaceMouse may not be enumerated yet either. Doing the handover into that gets you
a failed claim and a modal error dialog as the first thing you see after logging in.

With `--autostart` the app instead waits — up to two minutes — for both the device and
3DxService to be present, settles for a few seconds after that, and only then takes over.
If the device never appears it says so in a balloon and leaves the tray icon inactive
rather than popping a dialog; **Restart** from the menu picks up from there.

Autostart writes are now **read back and verified**, and a failure raises a dialog naming
the reason. The previous version swallowed every exception, so a toggle that silently did
nothing was indistinguishable from one that worked — until the next reboot, when nothing
started. Use `--autostart-status` to see the stored value and what it should be.

**The preflight gate used to defeat all of this.** It ran in `Main`, before the tray app
existed, and exited if the device or driver were missing — which at login is not a failure,
it is timing. Every bit of patience described above lived inside `TrayApp` and was never
reached. Only a missing `SmeShim.exe` is fatal now, because no amount of waiting produces
one; everything else waits.

### The log

A login that silently does nothing leaves no crash, no event and no window — just an
absence, with no way to tell "never launched" from "launched and gave up". So the app keeps
a rolling log:

```
%LOCALAPPDATA%\SpaceMouseDarkMode\log.txt
```

Also on the tray menu as **Open log**. A healthy login start looks like this:

```
--- start pid 48976 fromLogin=True exe=...\SpaceMouseDarkMode.exe
preflight: shim=True driver=True device=True
login start: waiting for device and driver
device and driver present; proceeding with handover
handover: theme=dark driverRunning=True
handover complete; renderer pid 46124
```

If autostart ever appears not to work again, that file says which of "never launched",
"waited and timed out" or "took over and the renderer died" actually happened.

### Why stopping is never hurried

The signal is a named event, `Local\SmeShim.Stop.v1`, which the renderer polls at the top
of its render loop. A hidden process has no console and no window, so neither Ctrl+C nor
`CloseMainWindow()` reaches it — the event is what makes a windowless renderer stoppable at
all.

The renderer does not stop the instant it is signalled, and that is deliberate: if the loop
is inside a frame submit it finishes that frame and drains the writer first. A writer
interrupted part-way through a payload leaves the device counting down bytes that never
arrive, and it then reads the next frame's header as pixel data — the panel shows permanent
noise that only re-enumerating the device clears.

Measured on this machine: **~150 ms idle, 6.5 s under USB load.** Both the app and
`--stop` wait 20 s and then *report* rather than escalating. An orphaned renderer is
annoying; a desynced panel needs the user to physically unplug the device.

## Other tools

| Tool | Purpose |
|---|---|
| `SmeDisplay.exe` | still images, colour bars, GIF playback, throughput benchmark |
| `HidInfo.exe` | HID enumeration, live report capture, feature/output reports |
| `HubDesc.exe` | unfiltered USB descriptors from the parent hub; `reset` attempts a device reset |
| `SmeBench.exe` | offline encoder benchmark, no USB |
| `SmeMotion.exe` | motion-report cadence: mean, spread and histogram of inter-report intervals |
| `SmeShim.exe --learn-keys` | print report `0x1C` codes as keys are pressed, to name the extended keys |
| `cfg_extract.py`, `lcd_bindings.py` | read the driver's XML config into key maps and per-application binding tables (run under WSL) |
| `mo.py` | Mach-O + Objective-C class-dump and disassembler (run under WSL) |
| `odc_extract.py` | extracts ODC-format cpio from macOS `.pkg` payloads |

### `SmeMotion.exe` — is the jitter the device or the client?

Opens HID input report `0x01` read-only and shared, so it runs alongside 3DxService without
disturbing it, and reports the *timing* of arrivals rather than the axis values.

```powershell
.\SmeMotion.exe 30 --csv motion.csv
```

Push the puck continuously for the whole window — it needs sustained displacement, because
the device sends nothing at all when centred, and intervals spanning a pause describe your
hand rather than the device. With no motion it exits cleanly after the window and says so.

Nominal cadence is 16 ms (~62 Hz). A tight distribution means the device and USB stack are
steady and a client that jitters is doing it in its own integration — see
[3DxWare-Architecture.md](../3DxWare-Architecture.md) §6, which explains why applying
reports as they arrive beats against vsync, and what to do instead. Run the same measurement
on Linux to compare the two platforms directly.

### Browser-integration tools

For the local WebSocket link that browser CAD applications use to reach the device. These
are PowerShell, need no build step, and are documented in
[Onshape-3DxWare-Protocol.md](../Onshape-3DxWare-Protocol.md).

| Tool | Purpose |
|---|---|
| `nlprobe.ps1` | Read-only survey of 3DxNLServer: bound ports, TLS certificate and trust anchors, CORS policy, which WebSocket sub-protocols are accepted, the discovery response |
| `nlclient.ps1` | Emulates the Onshape client over WAMP v1 through to steady state, answering the driver's tunnelled `self:read` calls. Opens a real session and takes focus |
| `dump-icons.ps1` | Collects every icon 3DxWare uses into `harvest/icons/` from all three sources, with a CSV index and an HTML contact sheet |
| `pestrings.ps1` | ASCII + UTF-16LE `strings` with a regex filter, for pulling procedure names out of the driver binaries |

```powershell
.\nlprobe.ps1                      # safe any time; nothing is opened or changed
.\nlclient.ps1 -Seconds 30         # close Onshape tabs first if you want to see motion
.\dump-icons.ps1                   # -> ..\harvest\icons\INDEX.html
.\pestrings.ps1 -Path 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe' -Pattern '3dx_rpc|self:'
```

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

`SmeShim.cs` is the config-driven renderer: `LCDCfg.xml` / `3DxServiceState.xml` /
profile parsing, label and icon resolution, the theme system and the 640x150 layout. It
pulls in `SmePong.cs` only for `PuckReader`.

Two toolchain notes:

- `csc.exe` here is C# 5 era: no `out var`, no `??`, no null-conditional. Keep it plain.
- Keep these sources **ASCII**. Round-tripping them through PowerShell mangled non-ASCII
  characters twice during development.

### Building without Windows

The offline paths of `SmeShim` (`--preview`, `--dump-labels`) were developed and tested on
Linux under Mono, which is worth knowing if you want to iterate on the renderer without the
hardware in front of you. `libgdiplus` provides `System.Drawing`, and `-langversion:5`
keeps you honest about what the in-box `csc.exe` will accept:

```sh
apt-get install -y mono-devel libgdiplus
mcs -langversion:5 -unsafe -main:ShimMain -out:SmeShim.exe \
    SmeShim.cs SmePong.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs \
    -r:System.Drawing -r:System.Xml
mono SmeShim.exe --preview=out.png --lcdcfg=../harvest/LCDCfg.sample.xml \
    --images=../harvest/images/3DxService
```

Fonts differ, so text metrics will not match Windows exactly. Everything that touches USB
or HID is Windows-only and reports that plainly rather than throwing.
