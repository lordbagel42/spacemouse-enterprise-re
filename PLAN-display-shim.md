# Plan: a dark-mode shim for the native 3Dconnexion LCD content

Goal: keep using the real 3Dconnexion software (motion, buttons, per-app profiles, Onshape
integration) but restyle what appears on the SpaceMouse Enterprise's 640x150 LCD — dark
mode being the first target.

Written before moving to a cloud container, so it records everything already established
and everything harvested from the live machine. **No hardware access from here on**, so the
design deliberately includes an offline preview path.

> **Status: built.** `tools/SmeShim.cs` implements approach C below, `tools/theme.ini`
> carries the themes and `tools/shim.ps1` does the handover. Steps 1–4 of §7 are done and
> were verified offline against the harvested samples; §7 step 5 (hardware) is the only
> thing outstanding. Two things in this plan turned out to be **wrong** and are corrected
> in §3 and §9: the resources DLL has no `STR_*` table, and the real label source is the
> profile's own `ButtonActions` block, which also carries embedded icons. §9 lists what
> the implementation actually does and what still needs the hardware.

---

## 1. Approaches considered, and why one was chosen

### A. Hook `WinUsb_WritePipe` inside 3DxService (true byte-level interception) — rejected

The most faithful idea: inject a DLL into `3DxService.exe`, intercept its bulk writes,
inflate the payload, recolour the pixels, re-deflate with `Z_FIXED`, forward.

Rejected because:

- It needs a **native** hook DLL. The machine has no C/C++ toolchain (`cl`, `gcc` absent;
  only the in-box .NET Framework `csc`). A managed DLL cannot be injected without a CLR
  bootstrap, which itself needs native code.
- Even done properly it is fragile: inline hooks break on driver updates, and any bug
  crashes 3DxService, which is also what feeds motion to applications.
- Re-deflating every frame inside their process would double the CPU cost of every LCD
  update.

### B. Theme it cooperatively via `LCDCfg.xml` — **tested and impossible**

`%LOCALAPPDATA%\3Dconnexion\3DxWare\Cfg\LCDCfg.xml` contains exactly the right knobs, and
`strings -el` on `3DxService.exe` shows the full supported `<Layout>` key set — including
`ButtonBackColor`, which is **absent from the file as written**, and which is very likely
why the button tiles render light with black text:

```
BackColor   ButtonBackColor   ButtonForeColor   ButtonPressBackColor
ButtonStyle ForeColor         LCDIntensity      TextSize
```

(The same keys are also accepted inside `<InfoLine>`, so that region can be themed
separately.)

**But this does not work.** Verified experimentally:

1. Added `<ButtonBackColor>#ff1b1f27</ButtonBackColor>` and set `ButtonForeColor` light.
2. Restarted `3DxService`.
3. 3DxService **deleted the file**, then regenerated it ~80 s later from internal state,
   with the original colours and no `ButtonBackColor`.

So `LCDCfg.xml` is **output only** — a state dump 3DxService writes for the on-screen
`3DxVirtualLCD.exe` to consume. Editing it achieves nothing. The real colour source is
internal (or in a settings store not yet located; `3DxSmartUi.exe` is the likely owner).

### C. Re-render the native content ourselves — **chosen**

The failed experiment revealed something better. `LCDCfg.xml` is a **live, structured
description of exactly what 3DxWare wants on the LCD**, rewritten whenever the focused
application or the button map changes. Watch that file and we know the native content
without touching a single USB byte of theirs.

Confirmed live: the `<InfoLine>` tracked application focus in real time, going from

```xml
<InfoLine><Text>claude</Text><ApplicationName>claude</ApplicationName>
  <Image><Source>C:\Program Files\WindowsApps\Claude_...\claude.exe</Source></Image>
```

to

```xml
<InfoLine><Text>Onshape</Text><ApplicationName>Onshape</ApplicationName>
  <Image><Source>[driver_images:Onshape.png]</Source></Image>
```

as focus changed. Note both forms of `<Source>`: a literal exe path (icon extracted from
the binary) and a `[namespace:file]` token resolved against the `xmlns:` declarations at
the top of the file:

```
xmlns:driver_images="C:/Program Files/.../3DxWinCore/Cfg/./images/3DxService/"
xmlns:device_images="C:/Program Files/.../3DxWinCore/Cfg/../images/"
```

So the shim is: **own the LCD, read their description of the frame, draw it in our theme.**

This needs no injection, no admin, no driver signing, and cannot crash 3DxService. It
composes with the existing handover (`panel.ps1`): 3DxService keeps doing input and app
integration, we own the panel.

Honest limitation: it is a *re-render*, not a byte-level intercept, so it will not be
pixel-identical to 3Dconnexion's own drawing. It reproduces the same information.

---

## 2. What `LCDCfg.xml` gives us

From the harvested samples (`harvest/LCDCfg.sample.xml`, `harvest/LCDCfg.regenerated.xml`):

```xml
<LCDCfg Default="false" xmlns:driver_images="..." xmlns:device_images="...">
 <Device>
  <Name>SpaceMouse Enterprise</Name>
  <VendorID>256f</VendorID> <ProductID>c633</ProductID>
  <Layout>
    <LCDIntensity>36</LCDIntensity>          <!-- 0..100, maps to feature report 0x11 -->
    <ButtonStyle>IconsAndText</ButtonStyle>  <!-- also: text-only / icon-only variants -->
    <TextSize>Small</TextSize>
    <BackColor>#cb484848</BackColor>         <!-- #aarrggbb -->
    <ForeColor>#ffe6e6e6</ForeColor>
    <ButtonForeColor>#ff000000</ButtonForeColor>
    <ButtonPressBackColor>#ff248dcf</ButtonPressBackColor>
  </Layout>
  <Filters><Rotation>true</Rotation><PanZoom>false</PanZoom><Dominant>false</Dominant></Filters>
  <InfoLine>
    <Text>Onshape</Text> <Slider/> <ButtonPressed/>
    <ApplicationName>Onshape</ApplicationName>
    <Image><Source>[driver_images:Onshape.png]</Source></Image>
  </InfoLine>
  <Button><V3DK>V3DK_MENU</V3DK></Button>    <!-- 39 slots, in display order -->
  ...
 </Device>
</LCDCfg>
```

The 39 slots on this device, in order:

```
MENU FIT TOP LEFT RIGHT FRONT BOTTOM BACK ROLL_CW ROLL_CCW ISO1 ISO2
1 2 3 4 TAB SPACE 5 6 7 8 9 10 ESC 11 ALT 12 SHIFT CTRL ROTATE
SAVE_VIEW_1 SAVE_VIEW_2 SAVE_VIEW_3 ENTER DELETE VIEW_1 VIEW_2 VIEW_3
```

Note this confirms the report-`0x1C` extended keys from the protocol doc are real
first-class buttons: `TAB`, `SPACE`, `ENTER`, `DELETE`, `11`, `12`, `VIEW_1..3`,
`SAVE_VIEW_1..3`.

`<V3DK>` gives the slot identity but **not** the label. Labels come from the active
application's profile.

## 3. Label resolution

Per-app profiles live in two places (user overrides win):

```
%APPDATA%\3Dconnexion\3DxWare\Cfg\*.xml                      (user, e.g. Onshape.xml)
C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\Cfg\*.xml    (shipped defaults)
```

Structure (see `harvest/Onshape.profile.xml`):

```xml
<AppCfg>
  <CfgProperties><ID>ID_STR_ONSHAPE</ID><InheritsFromID>ID_Default_Cfg</InheritsFromID></CfgProperties>
  <AppInfo><Signature><ExecutableName>...</ExecutableName></Signature></AppInfo>
  <Devices><Device><ButtonBank>
     <Button><Input><ActionID>V3DK_FIT</ActionID></Input>
             <Output><ActionID>Macro_Onshape_Fit</ActionID></Output></Button>
  </ButtonBank></Device></Devices>
</AppCfg>
```

So: `V3DK_x` -> `Output/ActionID` -> display string. Resolution order:

1. active app's user profile
2. active app's shipped profile
3. `Global.xml`
4. `ID_Default_Cfg` via `InheritsFromID`

`Output/ActionID` is namespaced: `Macro_*` (a keystroke from `<MacroTable>`),
`Driver_*` (driver actions like `Driver_LCDToggle`), or an app command id.

### Corrected while implementing

**The resources DLL is a dead end.** This plan assumed human-readable text for `STR_*`
tokens lived in the Win32 string table of `harvest/3DxService.en-US.resources.dll`. Parsing
its resource directory shows four `RT_STRING` blocks holding **13 strings**, all of them
service messages ("Driver not running.", "Battery: %d%% remaining"). There is no `STR_*`
table in that file at all. Wherever 3DxWare keeps those strings, it is not here.

**The profile carries its own labels, and its own icons.** `<AppCfg>` has a
`<ButtonActions>` block that the plan missed entirely:

```xml
<ButtonAction Type="AppCommand">
  <ID>AppCommand_Part Studio-revolve</ID>
  <Name>Revolve</Name>                                 <!-- the display label -->
  <Image Type="Data"><Data encoding="base64">iVBOR...</Data></Image>   <!-- 24x24 PNG -->
  <AppCmdID xml:space="preserve">Part Studio-revolve</AppCmdID>
</ButtonAction>
```

So application commands need no external lookup: name and icon are both inline. This is
strictly better than what was planned, and it is what `SmeShim` uses first.

**`3DxServiceState.xml` is the other half of the picture.** It names the live profile file
outright (`CfgProperties/FileName`), the focused application, and — importantly — the
**current button bank** (`AppInfo/CurrentButtonBank`). Profiles hold several banks
(`Part Studio`, `Assembly`, …) with different assignments, so without this the bank is a
guess. `SmeShim` reads it and says so in `--dump-labels` when the live bank is missing from
the profile chain and it has to fall back.

Remaining fallbacks, in order: a built-in table for `Driver_*` and bank actions, then
`MacroTable` membership (the macro ID is the label), then prettifying the ActionID
(`Macro_Onshape_Fit` -> `Fit`, `AppCommand_Part Studio-ruledSurface` -> `Ruled surface`),
then the V3DK's own name for an unassigned slot.

## 4. Architecture

```
 3DxService  --writes-->  LCDCfg.xml  --FileSystemWatcher-->  SmeShim
 (input, profiles,                                              |
  app integration)          app profiles ---------------------->|
                            glyph PNGs ------------------------>|
                            theme.ini -------------------------->|
                                                                v
                            HID report 0x1C (live press) --->  render 640x150
                                                                v
                                              existing Streamer -> bulk EP 0x01
```

Reuses unchanged: `SmeDisplay.cs` (BGR565 + fit + posterize), `DeflateFixed.cs`
(fixed-Huffman, mandatory), `SmeStream.cs` (pipelined encode/write), `SmeToolLib.cs`.

New: `SmeShim.cs` — parser, label resolver, themed renderer.

**Press highlighting** is better done natively than by parsing: `<ButtonPressed/>` in the
file is a placeholder, but we already read HID report `0x1C`, which gives the pressed
button code within ~5 ms. Reuse `PuckReader` from `SmePong.cs`.

**Brightness**: `<LCDIntensity>` maps directly onto feature report `0x11` (0..100), already
implemented.

## 5. Theme format

`theme.ini` next to the exe, so no rebuild to retune:

```ini
[dark]
BackColor            = #ff0d1017
ForeColor            = #ffe6eaf2
ButtonBackColor      = #ff1b1f27
ButtonForeColor      = #ffe6eaf2
ButtonBorderColor    = #ff2a3040
ButtonPressBackColor = #ff248dcf
InfoLineBackColor    = #ff141821
AccentColor          = #ff5abeff
TextSize             = Small
IconMode             = IconsAndText   ; or TextOnly / IconOnly
Posterize            = 1
Intensity            = 40             ; overrides LCDIntensity, -1 = follow the driver
```

Ship `dark` and `light`, plus `--theme=<name>` and `--follow-native` (use the colours from
LCDCfg.xml verbatim — useful for A/B comparison against the real thing).

## 6. Building it without hardware

Since the cloud container has no SpaceMouse, `SmeShim` gets:

- `--preview=out.png` — render one frame from a given `LCDCfg.xml` and write a PNG,
  no USB at all. Lets layout and theming be developed and reviewed offline.
- `--lcdcfg=<path>` — render from a harvested sample instead of the live file.
- `--dump-labels` — print the resolved V3DK -> label table for an app, to check resolution
  logic without rendering.

Both harvested samples plus the glyph set are committed, so the offline path is fully
exercisable.

Then on the real machine it is just:

```powershell
.\shim.ps1              # same handover order as panel.ps1
```

## 7. Order of work

1. `LCDCfg.xml` parser + `--dump-labels` (offline, testable against harvested samples).
2. Themed renderer + `--preview` PNG (offline; iterate on layout until it looks right).
3. Wire to `Streamer` + `FileSystemWatcher` + live press highlight.
4. `shim.ps1` handover launcher; `theme.ini` with dark/light.
5. Hardware verification — **needs the user**: does the dark-mode screen match the native
   layout, are labels correct per app, does press highlight track.

## 8. Open questions to settle on hardware

- Exact glyph for each `V3DK_*` / ActionID. 129 driver glyphs are harvested but the
  mapping is unconfirmed; `--dump-labels` will show which resolve and which do not.
- Whether the shipped `Default.xml` was harvested (it was not present at the expected
  path); may need to be located for the inheritance fallback.
- `TextSize` values beyond `Small`, and `ButtonStyle` values beyond `IconsAndText`.
- Where 3DxWare actually stores its LCD colours, if we ever want `--follow-native` to
  track user changes made in the Properties UI.

---

## 9. What was built

`tools/SmeShim.cs`, plus `tools/theme.ini` and `tools/shim.ps1`. Usage and the offline
workflow are in [tools/README.md](tools/README.md); this section is only the delta against
the plan above.

Departures from the plan, all deliberate:

- **Labels and icons** come from `ButtonActions` first, not a resources DLL — see §3.
- **The 39 slots are not all shown by default.** 640x150 divided 39 ways is about
  100x22 px per tile, and the native layout of the panel could not be measured from a
  cloud container, so the layout is configurable instead of guessed:
  `--slots=keys12` (the twelve function keys, 6x2, the default), `views`, `mods`, `saved`,
  `all`, `assigned`, `'+'`-joined, plus `--cols=N`. `--slots=all --cols=8` fits all 39 and
  is legible. **This is the main thing to tune against the real panel.**
- **Overflow is reported, not hidden.** If the chosen slot set cannot fit at a legible tile
  height, the info line shows `+N`.
- **A theme is any ini section.** `[dark]`, `[light]`, `[native]` ship built into the exe;
  `theme.ini` overrides them key by key and can add new ones (an `[amber]` example is
  included). `--theme=native` takes the colours from `LCDCfg.xml` verbatim, which is the
  A/B comparison mode the plan asked for.
- **Frames are event-driven, not streamed.** A frame goes out only on a change — app
  switch, button press, bank change — and `--refresh=30` resends every 30 s as insurance
  against a lost frame. An idle shim uses no bus at all, which matters given the
  contention finding in the protocol reference. `--fps` only caps change bursts.
- **`--learn-keys`** was added: it prints report `0x1C` codes as keys are pressed, and the
  `[extended-keys]` section of `theme.ini` turns them into `V3DK` names. This is a route to
  closing the "extended key codes are unnamed" item in the protocol reference, and it is
  what makes those keys highlight when pressed.
- **`--press=V3DK_6,V3DK_3`** forces a pressed state so the highlight can be reviewed in
  `--preview` with no hardware.

Verified offline, against `harvest/`: all 39 slots parse; the Onshape profile's two
`AppCommand` labels and their embedded icons resolve; the `MacroTable` entry resolves; 29
of 39 slots find a driver glyph; every theme renders; press highlighting draws. The
renderer was developed under Mono on Linux, going through the real BGR565 + posterize +
fixed-Huffman path and decoding back to PNG, so the previews are byte-accurate to what the
panel would show.

### Still needs the hardware

Each of these has a step-by-step procedure in [RUNBOOK.md](RUNBOOK.md) §10.

1. **Does `LCDCfg.xml` keep updating while the shim owns the LCD?** The whole design rests
   on it. 3DxService writes the file for `3DxVirtualLCD.exe`, and it should not care that
   its own USB write failed — but that was never tested with the interface held by someone
   else. If it stops updating, the fallback is to poll `3DxServiceState.xml`, which tracks
   focus independently.
2. **Layout.** Which slots the native panel actually shows, and in what arrangement.
   Everything needed to match it is a `theme.ini` edit.
3. **Latency of an app switch.** 3DxService took ~80 s to regenerate `LCDCfg.xml` in one
   observation. If that is the normal cadence rather than an artefact of the file having
   been deleted, the shim will lag app switches badly and will need to drive the info line
   from `3DxServiceState.xml` instead.
4. **The two inferred glyphs**, `V3DK_MENU` -> `Driver_ShowDriverGUI.png` and `V3DK_ROTATE`
   -> `Driver_ToggleRotations.png`. Guessed from what the keys do, not from a filename
   match.
5. **`<Filters>` semantics.** Partly settled: the rotation lock is `<PanZoom>`, not
   `<Rotation>`, so the panel draws a LOCK chip from `<PanZoom>` and a DOM chip from
   `<Dominant>`. What `<Rotation>` means is still unknown — it reads `true` in every sample
   and in both states of the lock, so it gets no chip until something is found to move it.
   `<Dominant>` has only ever been seen `false`. See RUNBOOK §10.7.
6. **Extended key codes**, via `--learn-keys`.
