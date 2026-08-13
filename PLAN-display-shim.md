# Plan: a dark-mode shim for the native 3Dconnexion LCD content

Goal: keep using the real 3Dconnexion software (motion, buttons, per-app profiles, Onshape
integration) but restyle what appears on the SpaceMouse Enterprise's 640x150 LCD — dark
mode being the first target.

Written before moving to a cloud container, so it records everything already established
and everything harvested from the live machine. **No hardware access from here on**, so the
design deliberately includes an offline preview path.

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
`Driver_*` (driver actions like `Driver_LCDToggle`), or an app command id. Human-readable
text for `STR_*` tokens is in the Win32 string table of
`harvest/3DxService.en-US.resources.dll` (RT_STRING resources — parse rather than guess).
Where no friendly name exists, fall back to prettifying the ActionID
(`Macro_Onshape_Fit` -> `Fit`).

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
