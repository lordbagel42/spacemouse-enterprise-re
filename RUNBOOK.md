# Runbook: install and run the LCD shim

Written to be followed start to finish by someone — or something — that has not seen this
repository before, on the machine with the SpaceMouse plugged in.

Read [§0](#0-the-one-thing-that-can-go-wrong) before running anything that touches the
panel. Everything in [§4](#4-offline-checks-run-these-first) is safe and needs no hardware;
do that first, because it catches most problems before the device is involved.

- **Goal:** `SmeShim.exe` re-renders 3DxWare's own LCD content in a theme you choose
  (dark mode), while 3DxService keeps doing motion, buttons and per-app profiles.
- **Design and rationale:** [PLAN-display-shim.md](PLAN-display-shim.md)
- **Protocol:** [SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md)
- **Tool reference:** [tools/README.md](tools/README.md)

---

## 0. The one thing that can go wrong

**Never `Stop-Process -Force` anything that is streaming to the panel.**

The display protocol is a 512-byte header declaring a payload length, followed by exactly
that many payload bytes. Kill a writer part-way through a payload and the device keeps
counting down bytes that never arrive, then reads the next session's header as pixel data.
The panel shows permanent noise and **does not recover on its own**.

`WinUsb_ResetPipe`, throwaway frames, `IOCTL_USB_HUB_CYCLE_PORT` and
`CM_Query_And_Remove_SubTree` were all tried and none of them clear it. The only fixes are
to replug the device or `pnputil /restart-device` from an elevated prompt — see
[§8](#8-if-the-panel-shows-garbage).

Stop the shim with **Ctrl+C in its window** or `.\stop.ps1`. That is the whole rule.

---

## 1. What you need

| | |
|---|---|
| OS | Windows 10/11, x64 |
| Hardware | 3Dconnexion SpaceMouse Enterprise (`256f:c633`), connected by USB |
| Software | 3DxWare 10 installed and running (`3DxService.exe`) |
| Toolchain | none to install — the build uses the in-box .NET Framework compiler |
| Privileges | none, except to *recover* a desynced panel |

Only the Enterprise has the LCD. Other SpaceMice will not work with the shim.

Verify all of it in one go:

```powershell
# 1. the device is present
Get-PnpDevice -PresentOnly | Where-Object { $_.InstanceId -like 'USB\VID_256F&PID_C633*' } |
    Select-Object Status, FriendlyName, InstanceId

# 2. 3DxWare is installed and running
Test-Path 'C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\3DxService.exe'
Get-Process 3DxService -ErrorAction SilentlyContinue

# 3. the compiler is where build.ps1 expects it
Test-Path 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'

# 4. 3DxService is writing the files the shim reads.
#    NOTE the two are NOT siblings: LCDCfg.xml is in Cfg\, the state file is one level up.
Get-Item "$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg\LCDCfg.xml" | Select-Object FullName, LastWriteTime
Get-Item "$env:LOCALAPPDATA\3Dconnexion\3DxWare\3DxServiceState.xml" | Select-Object FullName, LastWriteTime
```

All four must succeed. If (4) is missing, see
[troubleshooting](#9-troubleshooting) — the shim has nothing to render without it.

> If `LCDCfg.xml` turns up under `%APPDATA%` rather than `%LOCALAPPDATA%`, that is fine:
> the shim searches both. Note which one it was, because it is worth recording.

> **`LCDCfg.xml` is rewritten, not updated in place.** 3DxService deletes and recreates
> it, so a check that runs in that window reports the file missing when nothing is wrong.
> Re-run it before concluding anything. Observed on 10.8.x / driver 17.9.13.

---

## 2. Get the code

```powershell
git clone https://github.com/lordbagel42/spacemouse-enterprise-re.git
cd spacemouse-enterprise-re
git checkout dark-mode-shim
```

The repository is private, and `harvest/` holds files captured from an installed 3DxWare
that are 3Dconnexion's copyright, not ours. They are reference material for
interoperability. Do not publish the repository without deleting that directory.

---

## 3. Build

```powershell
cd tools
.\build.ps1
```

Expect one `building X.exe ... ok` line per tool, `SmeShim.exe` among them. If PowerShell
refuses to run the script:

```powershell
powershell -ExecutionPolicy Bypass -File .\build.ps1
```

If `build.ps1` fails but you want just the shim, this is the exact command it runs:

```powershell
& 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe' /nologo /unsafe /optimize+ `
   /out:SmeShim.exe /main:ShimMain /r:System.Drawing.dll /r:System.Xml.dll `
   SmeShim.cs SmePong.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs
```

`csc.exe` here is C# 5 era: no `out var`, no `??`, no null-conditional operators. If you
edit the sources, keep them plain and keep them **ASCII** — round-tripping non-ASCII
through PowerShell mangled these files twice during development.

---

## 4. Offline checks: run these first

None of this opens the device or touches USB. It is the fastest way to find out whether
label resolution is working on *this* machine, and it cannot break anything.

### 4.1 Does it read the live config?

```powershell
.\SmeShim.exe --dump-labels
```

Reads the live `LCDCfg.xml` and `3DxServiceState.xml` that 3DxService is writing right now.
You are looking for:

- `LCDCfg :` pointing at a real path under your profile
- `info line : text='<whatever app has focus>'`
- `slots in file: 39`
- `state : app='...' bank='...'` — **not** `(no 3DxServiceState.xml ...)`
- `mode shown : 'Part Studio'` (or whatever mode you are in) — see
  [§4.3](#43-is-the-mode-right)
- a **non-empty profile chain**
- a table where the assigned slots have real labels, not just `1`, `2`, `3`

A run against the committed samples looks like this, for comparison:

```powershell
.\SmeShim.exe --dump-labels --lcdcfg=..\harvest\LCDCfg.sample.xml `
              --state=..\harvest\3DxServiceState.sample.xml `
              --profile=..\harvest\Onshape.profile.xml --slots=all
```

```
slots in file: 39
profile chain:
  Onshape.profile.xml  id=ID_STR_ONSHAPE banks=[Part Studio] actions=2 icons=2 macros=2
...
V3DK_6   AppCommand_Part Studio-ruledSurface  Ruled surface  embedded  ButtonActions:Onshape.profile.xml
V3DK_7   N                                    N              -         MacroTable:Onshape.profile.xml
V3DK_12  AppCommand_Part Studio-revolve       Revolve        embedded  ButtonActions:Onshape.profile.xml
...
39 slots shown, 3 assigned, 29 with a loadable icon
```

The `Source` column says where every label came from, so a wrong label tells you which
file to go and look at. An icon name with a trailing `!` failed to load.

### 4.2 What will the panel actually look like?

```powershell
.\SmeShim.exe --preview=preview.png
.\SmeShim.exe --preview=preview-all.png --slots=all --cols=8
.\SmeShim.exe --preview=preview-press.png --press=V3DK_6,V3DK_3
```

Open the PNGs. They go through the real BGR565 + posterize + fixed-Huffman path and decode
back, so they are **byte-accurate to what the panel would show**, colour loss included.
`--press=` fakes a pressed state so the highlight can be checked without touching the
device.

Each run also prints the payload size and the frame time it implies:

```
payload 5909 bytes (32.6x compression) -> 34.7 ms/frame, ceiling 28.8 fps
```

Frames are event-driven, so this is not a throughput budget — it only bounds how fast a
burst of changes can redraw.

Iterate on `theme.ini` here, before going anywhere near the hardware.

### 4.3 Is the mode right?

The info line reads `Onshape | Part Studio`. That second part is the **button bank** — how
3DxWare models an application's modes, and what swaps the button map underneath you. It
comes only from `3DxServiceState.xml`, so it is the first thing to lose if that file is not
found.

With the application open, switch between a Part Studio and an Assembly (or the equivalent
in your CAD tool) and run this after each:

```powershell
.\SmeShim.exe --dump-labels | Select-String 'state|mode shown|button bank'
```

```
state       : app='Onshape' exe='3dxnlserver.exe' bank='Assembly' bankname='Assembly'
mode shown  : 'Assembly'
```

- **`bank=` tracks the mode you are in** → correct, and the panel will show it.
- **`mode shown : (none - no bank reported)`** → `3DxServiceState.xml` was not found. Fix
  that first; without it the button *labels* are also resolving from whatever bank the
  profile happens to default to, not the live one.
- **`mode shown : (hidden - bank is 'Default' ...)`** → the application only has the one
  bank, so there is no mode to show. Set `ShowBank = always` in `theme.ini` if you want it
  displayed regardless.
- **A `note: live button bank '<X>' is not in the profile chain` line** → the mode is being
  reported correctly but the profile has no assignments for it, so the labels come from
  another bank and will be wrong. That is a profile problem, not a shim problem — assign
  the buttons for that mode in 3Dconnexion's own settings UI.

---

## 5. Going live

```powershell
.\shim.ps1
```

That script exists because **WinUSB access to the vendor interface is exclusive** and a
healthy `3DxService` holds it. It does three things in this order, and the order is the
whole point:

1. stop `3DxService`, which releases the LCD interface
2. start `SmeShim`, which claims it
3. start `3DxService` again — it no longer gets the LCD, but it keeps doing motion,
   buttons, per-app profiles and application integration

Expect `1/3` … `3/3` progress lines, then `SmeShim is up and owns the LCD.` and
`3DxService is up (without the LCD, which SmeShim now owns).`

**Applications that were already open when 3DxService restarted may need restarting to
reconnect. For Onshape, reload the tab.** This is not optional and it is the single most
common "the puck stopped working" report.

Useful variants:

```powershell
.\shim.ps1 --theme=light
.\shim.ps1 --theme=native            # 3Dconnexion's own colours, for A/B comparison
.\shim.ps1 --slots=all --cols=8      # all 39 slots instead of the 12 function keys
.\shim.ps1 --brightness=40 --fps=20
.\shim.ps1 --verbose                 # prints resolution warnings as they happen
```

`.\SmeShim.exe --help` lists everything.

### Autostart at login

Point the shortcut at `shim.ps1`, never at `SmeShim.exe` — the handover is the point:

```powershell
$a = New-ScheduledTaskAction -Execute "powershell.exe" `
        -Argument "-WindowStyle Hidden -ExecutionPolicy Bypass -File `"$PWD\shim.ps1`""
Register-ScheduledTask -TaskName "SpaceMouse shim" -Action $a `
        -Trigger (New-ScheduledTaskTrigger -AtLogOn) -Settings (New-ScheduledTaskSettingsSet)
```

---

## 6. Stopping

```powershell
.\stop.ps1
```

Closes the shim gracefully and starts `3DxService` so it takes the LCD back. Ctrl+C in the
shim's own console window does the same thing. Re-read [§0](#0-the-one-thing-that-can-go-wrong)
if you are tempted to do anything else.

---

## 7. Tuning

`tools/theme.ini` sits next to the exe and is read at startup, so retuning is an edit and a
restart — no rebuild. Any section name is a theme: `--theme=amber` uses `[amber]`, which
ships as a worked example. Keys are documented in the file itself.

The layout is the part most likely to need work, because the native panel's arrangement
could not be measured remotely:

| Key / flag | Effect |
|---|---|
| `Slots` / `--slots=` | `keys12` (default, the twelve function keys), `views`, `mods`, `saved`, `all`, `assigned`, or explicit `V3DK_*` names, `+`-joined |
| `Columns` / `--cols=` | grid width; `--slots=all --cols=8` fits all 39 legibly |
| `InfoLine` / `--info=` | `top`, `bottom`, `off` |
| `IconMode` | `IconsAndText`, `TextOnly`, `IconOnly` |
| `Posterize` / `--posterize=` | 0–3, bits dropped per channel; higher = smaller frames |
| `Intensity` / `--brightness=` | LCD backlight 0–100; `-1` follows `LCDIntensity` from `LCDCfg.xml` |

If the info line shows `+N`, that many slots did not fit — raise `Columns`, shrink the slot
set, or turn the info line off.

---

## 8. If the panel shows garbage

```powershell
.\recover.ps1
```

It prints the exact `pnputil` command for this machine. Recovery needs the device to
**re-enumerate**: unplug and replug it (no admin), or from an elevated prompt:

```powershell
pnputil /restart-device "<instance id that recover.ps1 printed>"
```

Then confirm the panel is healthy again — note this needs the interface free, so stop the
shim first:

```powershell
.\SmeDisplay.exe bars
```

Colour bars, left to right: white yellow cyan green magenta red blue black.

---

## 9. Troubleshooting

| Symptom | Cause | Fix |
|---|---|---|
| `CreateFile failed 5 (access denied)` | `3DxService` still holds the vendor interface | Use `.\shim.ps1`, don't launch `SmeShim.exe` directly |
| `ERROR: no LCDCfg.xml found` | 3DxService has never written it, or it is somewhere unexpected | Confirm 3DxService is running; `Get-ChildItem $env:LOCALAPPDATA,$env:APPDATA -Recurse -Filter LCDCfg.xml -ErrorAction SilentlyContinue`; then pass `--lcdcfg=<path>` |
| Labels are just `1`, `2`, `3` … | No profile resolved — `--dump-labels` will show an empty profile chain | Check the `profile=` path in `--dump-labels`; pass `--profile=<path>` or `--cfgdir=<dir>` |
| Labels are from the wrong mode | The live button bank is missing from the profile, so it fell back | `--dump-labels` says so explicitly. Expected when 3DxService reports e.g. `Assembly` and the profile only carries `Part Studio` |
| Icons missing | Glyph directory not found, or the glyph is SVG-only | `--dump-labels` lists the directories it searched at the bottom; GDI+ cannot rasterise SVG, so about a dozen driver glyphs are skipped by design |
| Panel doesn't follow app focus | 3DxService is not running, so nothing updates `LCDCfg.xml` | Never use `shim.ps1 -NoDriver` for normal use; check `Get-Process 3DxService` |
| Panel is right but the puck stops controlling apps | Apps were open across the 3DxService restart | Restart the app; for Onshape reload the tab |
| **Onshape (or any browser CAD) stops connecting, and reloading the tab and restarting the browser both fail** | `3DxNLServer.exe` crashes ~20 s after 3DxService is stopped for the handover, and restarting 3DxService does not bring it back. Confirmed in the Application event log | `Start-Process 'C:\Program Files (x86)\3Dconnexion\3DxWare\3DxNLServer\bin\3DxNLServer.exe'` then reload the tab. `SpaceMouseDarkMode.exe` and `shim.ps1` now do this for you |
| Whole machine stutters, keyboard included | USB bus contention — full-speed device sharing a controller | Lower `--fps`, raise `--posterize`. Frames are event-driven so idle costs nothing; see the bandwidth warning in `tools/README.md` |
| Theme has no effect | Section name not found | The shim prints `WARNING: no theme '<name>' in ...`. It looks for `theme.ini` beside the exe, then in the current directory |
| Labels read `STR_MACRO_ALIGNWINDOWLEFT`, `STR_COPY` … | The locale string table was not found, so resource tokens went unresolved | `--dump-labels` ends with a `string table:` line. It should name a real `en-US.xml` and a few hundred entries; if it says `(none found)`, check `<Cfg>\en-US.xml` exists |
| Mode never shows, labels come from the wrong bank | `3DxServiceState.xml` not found | It lives in `3DxWare\`, **not** `3DxWare\Cfg\`. `--dump-labels` prints `state :` — if that says `(no 3DxServiceState.xml ...)`, pass `--state=<path>` |

---

## 10. Verifying the parts that were never tested on hardware

This shim was written in a cloud container with no SpaceMouse attached. Everything offline
was verified; the list below was not, and these are the procedures to close it out. They
are ordered by how much rests on them.

> **Status, 2026-08-16, on a SpaceMouse Enterprise with 3DxWare 10.8.x (driver 17.9.13.2949):**
> 10.1 and 10.2 are now **verified on hardware** — see the notes in each section. 10.3–10.7
> remain open, and 10.4 in particular needs eyes on the physical panel.

### 10.1 Does `LCDCfg.xml` keep updating while the shim owns the LCD?

**The load-bearing check.** The entire design assumes 3DxService keeps writing that file even though its own USB write
now fails. If it stops, the shim freezes on whatever it last read.

> **Verified: yes.** With SmeShim holding the vendor interface, focus was moved to Chrome
> and then an Onshape tab was reloaded. `<ApplicationName>` went `Chrome` → `Onshape` and
> `LastWriteTime` advanced with it, within ~15 s. The fallback described below is not
> needed. 3DxServiceState.xml keeps updating too.

```powershell
$lcd = "$env:LOCALAPPDATA\3Dconnexion\3DxWare\Cfg\LCDCfg.xml"
.\shim.ps1
(Get-Item $lcd).LastWriteTime
Select-String '<ApplicationName>' $lcd
# now switch focus to a different application and leave it there for ~90 seconds
(Get-Item $lcd).LastWriteTime
Select-String '<ApplicationName>' $lcd
```

- **Timestamp and app name both change** → the design holds, nothing to do.
- **Neither changes** → the shim cannot follow focus this way. Fall back to polling
  `3DxServiceState.xml`, which tracks focus independently and updates for other reasons —
  `SmeShim` already parses it, so the change is to drive the info line and the profile
  lookup from that file instead of from `LCDCfg.xml`.

### 10.2 Does the mode follow you between Part Studio, Assembly and Drawing?

`3DxServiceState.xml` is watched alongside `LCDCfg.xml`, so a mode change should reach the
panel within about a second. Verified offline against both bank values; never verified live.

> **Verified: yes, for Part Studio and Assembly.** Switching between them in Onshape moves
> `<CurrentButtonBank>` between `Part Studio` and `Assembly`, and `--dump-labels` follows
> within ~8 s.
>
> **A Drawing is not a bank.** 3DxWare reports it as a *separate application* —
> `app='Onshape Drawings'`, bank `Default` — with its own profile and its own
> `navlib\Onshape Drawings.user.config`. So the info line correctly reads `Onshape
> Drawings` with no mode suffix rather than `Onshape | Drawing`. Do not go looking for a
> `Drawing` bank; there isn't one.

With the shim running, move between a Part Studio and an Assembly and watch the info line
after the application name. If it does not follow, check whether the file itself is moving:

```powershell
$st = "$env:LOCALAPPDATA\3Dconnexion\3DxWare\3DxServiceState.xml"
Select-String '<CurrentButtonBank>' $st
# switch mode in the application, then
Select-String '<CurrentButtonBank>' $st
```

That path is **not** inside `Cfg\` — `LCDCfg.xml` is, and the state file is one level up.
The file also holds one `<CurrentButtonBank>` per known application, so read the block for
the application that currently has focus rather than the first match.

If the file tracks the mode but the panel does not, the watcher is the problem. If the file
does not track it either, 3DxService is not reporting the mode while it lacks the LCD, and
that is the same root cause as [10.1](#101-does-lcdcfgxml-keep-updating-while-the-shim-owns-the-lcd).

### 10.3 How long does an app switch take to appear?

Same procedure, but time it. One observation during development showed ~80 s between the
file being deleted and being regenerated. If that is the normal cadence rather than an
artefact of the file having been hand-edited, focus changes will lag badly and 10.1's
fallback becomes necessary regardless of the answer to 10.1.

### 10.4 What does the native panel actually show?

The layout was a judgement call, not a measurement. Compare directly:

```powershell
.\stop.ps1                     # hands the LCD back to 3DxWare
# photograph the native panel
.\shim.ps1 --theme=native      # their colours, our layout
# photograph again, compare
```

Then match it with `Slots` and `Columns` in `theme.ini` (see [§7](#7-tuning)). Record what
the native arrangement is — it is worth writing into `PLAN-display-shim.md` either way,
since nobody has documented it.

### 10.5 Name the extended keys

Closes a genuine open item in the protocol reference: the Enterprise's extra keys appear
**only** in HID report `0x1C`, and their code space has never been mapped to names. The
codes seen on one unit were 36, 37, 77, 78, 103, 104, 175 and 176.

```powershell
.\stop.ps1
.\SmeShim.exe --learn-keys
```

Press each of these **once, individually**, and write down the code it prints: Tab, Space,
Enter, Delete, key 11, key 12, View 1, View 2, View 3. Then put the mapping in the
`[extended-keys]` section of `theme.ini`:

```ini
[extended-keys]
77 = V3DK_TAB
78 = V3DK_SPACE
```

Those keys then highlight when pressed, like all the others. Send the table back — it
belongs in §2.5 of the protocol reference.

### 10.6 Two glyphs that were guessed

`V3DK_MENU` is rendered with `Driver_ShowDriverGUI.png` and `V3DK_ROTATE` with
`Driver_ToggleRotations.png`. Both were inferred from what the key does, not from a
filename match. Compare against the native panel; the mapping is in `Names.Glyphs` in
`SmeShim.cs`.

### 10.7 What `<Filters>` means, and how the lock key works ✅

`LCDCfg.xml` carries `<Rotation>`, `<PanZoom>` and `<Dominant>` booleans, drawn by the shim
as ROT / PAN / DOM chips that light when `true`.

**`<PanZoom>` is the rotation lock.** Settled by watching the file while pressing the key:

```
Rotation=true  PanZoom=false  Dominant=false   <- unlocked
Rotation=true  PanZoom=true   Dominant=false   <- press: LOCKED, pan/zoom only
Rotation=true  PanZoom=false  Dominant=false   <- press: unlocked
Rotation=true  PanZoom=true   Dominant=false   <- press: LOCKED
```

So `PanZoom=true` means "pan/zoom only, rotations suppressed" — the state where the puck
still pans and zooms but will not rotate the view.

**`<Rotation>` is not the lock flag**, which is the thing the earlier guess got wrong. It
read `true` before, during and after every toggle. Its actual meaning is still unknown; it
has never been observed as `false`. `<Dominant>` likewise stayed `false` throughout and
belongs to the separate dominant-axis filter.

The practical consequence for the shim: **the ROT chip is not a lock indicator.** It is lit
permanently because `<Rotation>` is permanently `true`. The chip that actually moves is
PAN. `SmeShim.cs` renders all three from `Cfg.FilterRotation` / `FilterPanZoom` /
`FilterDominant`, so the rendering is faithful to the file — but a reader looking at ROT to
tell whether rotation is locked will be misled every time.

The key itself is `V3DK_ROTATE` (report `0x1C` code 27, labelled `Rot`), bound to
`Driver_ToggleRotations` in 759 of the 777 application banks. That action is
`Type="Driver"`, meaning 3DxService consumes it internally: the press is never forwarded to
the focused application, so an app cannot see or veto it. Nothing is written to the device —
there is no LED for this key on the Enterprise, and the state is not recorded in
`3DxServiceState.xml` either (`<CurrentAxisBank>` stays empty). It lives in 3DxService's
memory and is published only through `LCDCfg.xml`.

**Filtering is therefore host-side.** The device keeps sending all six axes regardless; the
driver zeroes the rotation components before they reach the application. A Linux client has
to implement the lock itself — there is no report to send and nothing to read back.

**The lock is global**, and confirmed so: engaged once, `<PanZoom>` stayed `true` across a
dozen focus changes through a terminal, Bambu Studio, the desktop and an Onshape assembly
without the key being touched again. Where it reads `false` — `LockApp`, `SearchHost` — the
reason is that there is no navigable application in focus, not per-application memory.

**`<Rotation>` is the application's rotatability, not your setting.** It flips on its own
inside a navlib application as context changes (observed in an Onshape assembly, with
`<PanZoom>` steady), matching navlib's `view.rotatable`. Do not read it as the lock.

Also worth knowing: `LCDCfg.xml` and `3DxServiceState.xml` are **not updated atomically**,
so polling both can yield an impossible pairing such as `app=Bambu Studio` with
`bank=Assembly`. Re-read until they agree. See §5.3 of the protocol reference.

---

## 11. Working on this without the hardware

The offline paths run anywhere, including Linux under Mono — which is how the renderer was
developed in the first place:

```sh
apt-get install -y mono-devel libgdiplus
cd tools
mcs -langversion:5 -unsafe -main:ShimMain -out:SmeShim.exe \
    SmeShim.cs SmePong.cs SmeStream.cs SmeDisplay.cs SmeToolLib.cs DeflateFixed.cs \
    -r:System.Drawing -r:System.Xml

mono SmeShim.exe --preview=out.png --slots=all --cols=8 \
    --lcdcfg=../harvest/LCDCfg.sample.xml \
    --state=../harvest/3DxServiceState.sample.xml \
    --profile=../harvest/Onshape.profile.xml \
    --images=../harvest/images/3DxService
```

`-langversion:5` matters: Mono's compiler accepts far more than the in-box `csc.exe` will,
and that flag is what stops you writing something that only builds on Linux.

Fonts differ, so text metrics will not match Windows exactly — layout work transfers,
pixel-exact spacing does not. Anything that touches USB or HID is Windows-only and says so
plainly instead of throwing.

Two harvested `LCDCfg` samples are committed and differ usefully: `LCDCfg.sample.xml` has a
literal `.exe` path as its info-line image source, and `LCDCfg.regenerated.xml` has a
`[driver_images:Onshape.png]` namespace token. Test against both.
