# How 3DxWare works, and why a Linux client feels different

3Dconnexion's Windows software is not a driver in the usual sense. It is a small
distributed system: a service that owns the device, several satellite processes, a layered
XML configuration store, and **four different ways of delivering motion to an
application** — one of which does not deliver motion at all but drives the application's
camera directly.

This document is about the software, not the wire protocol. For the device itself see
[SpaceMouse-Enterprise-Protocol.md](SpaceMouse-Enterprise-Protocol.md); for the browser
transport see [Onshape-3DxWare-Protocol.md](Onshape-3DxWare-Protocol.md).

It was written to answer two practical questions:

- **Why does the same puck feel smooth on Windows and jittery on Linux?** (§6)
- **Where does "speed" actually live?** (§5)

**Verification.** ✅ marks something observed on this machine or read out of the shipped
files. ⚠️ marks a reading of how it must work, consistent with the evidence but not
exercised. The distinction matters here more than usual, because a lot of this is a
plausible story about someone else's closed source, and the parts that are genuinely
inferred are the parts most likely to be wrong.

---

## 1. The processes ✅

Observed running together on a machine with one Enterprise attached:

| Process | Where | What it does |
|---|---|---|
| `3DxService.exe` | `3DxWinCore\` | **The core.** Owns the USB device, resolves profiles, transforms motion, dispatches buttons, renders the LCD. Everything else is a satellite. |
| `3DxProfileServer.exe` | `3DxWinCore\` | Serves profile/command data to applications. Seen running as **two instances** — one per consumer, apparently, since it is referenced nowhere in the configuration tree. ⚠️ |
| `3DxNLServer.exe` | `3DxNLServer\bin\` (x86) | Bridge for browser CAD. Listens on `127.51.68.120:8181` and `:8182`. ✅ |
| `3DxPieMenus.exe` | `3DxWinCore\` | Draws radial menus (`RadialMenu_*` actions). |
| `3DxVirtualLCD.exe` | `3DxWinCore\` | On-screen replica of the LCD; what `V3DK_VIRTUALLCD` toggles. |
| `3DxSmartUi.exe` | `3DxWinCore\` | The properties panel. Not resident. |
| `3DxNumpad.exe`, `3DxHome.exe`, `3DxTrainer.exe`, `3DxManuals.exe` | | On-screen numpad, launcher, tutorial, manual viewer. Not resident. |
| `3DxUpload.exe` | `3DxAnalytics\` | Telemetry upload. Writes `AppUsageStats.xml`. |
| `3DxDFU.exe`, `3DxPair.exe` | | Firmware update; wireless pairing. |

Only `3DxService` matters for input. A Linux client replaces that one process and, if it
wants browser CAD, `3DxNLServer`.

---

## 2. Configuration: four layers, then inheritance ✅

`Global.xml` declares a `CfgChain` of directories, searched in order:

| Order | Path | Writable |
|---|---|---|
| 1 | `%APPDATA%\3Dconnexion\3DxWare\Cfg\` | yes — the only layer the UI writes |
| 2 | `%PROGRAMDATA%\3Dconnexion\3DxWare\Cfg\` | no — for profiles an ISV installs |
| 3 | `%PROGRAMFILES%\...\3DxWinCore\Cfg\` | no — 286 configuration files, 282 of them application profiles |

Within that, three rules that are each easy to get wrong:

1. **Same-ID files are an overlay pair, not a conflict.** A user file holds only what
   changed and sets `InheritsFromID` to *its own* ID. That self-reference means *stop*, not
   *recurse*. Merge every file sharing an ID before following the chain.
2. **A bank is a mode, not a fallback.** Only a bank literally named `Default` may be
   merged underneath another. Falling back to whichever bank is listed first leaks one
   mode's bindings into all of them.
3. **Applications define their own actions**, inline in their profile, with display name
   and a base64 PNG (`AppCommand_*`). Build the action table from the whole chain.

`tools/lcd_bindings.py` implements all three; §5.3 of the protocol reference has the
detail.

### What the driver publishes back ✅

| File | Direction | Contents |
|---|---|---|
| `%LOCALAPPDATA%\...\3DxWare\3DxServiceState.xml` | driver → world | focused app, profile path, live `CurrentButtonBank`, firmware version |
| `%LOCALAPPDATA%\...\3DxWare\Cfg\LCDCfg.xml` | driver → world | everything on the LCD, plus the motion `Filters` |

Both are **output only** — editing them achieves nothing, and `LCDCfg.xml` is deleted and
recreated rather than updated in place. They are also **not updated atomically with each
other**: polling both yielded `app=Bambu Studio` with `bank=Assembly`, an Onshape-only
bank. Re-read until they agree. ✅

---

## 3. Input: what the device actually sends ✅

One HID collection, Generic Desktop / Multi-axis Controller, 13-byte input reports.

| Report | Contents |
|---|---|
| `0x01` | six signed 16-bit axes, **logical range ±350** |
| `0x03` | 31-bit button bitmap |
| `0x1C` | scalar scan code — the only place the Enterprise's extended keys appear |
| `0x1D` | long press (configured; never observed firing) |

Two properties of the motion stream that a client has to design around:

- **~62 Hz while displaced, then silence.** The device stops sending when the puck
  returns to centre. The last report is all-zero, so "no reports arriving" means *hold the
  last value*, not *zero*. A client that decays to zero on silence will stutter.
- **Values are absolute displacement, not deltas.** Report `0x01` is where the puck *is*.
  Integration is the client's job, and it is where the timing problem lives (§6).

---

## 4. The four delivery paths ⚠️

This is the part that explains most behavioural differences, and the part least visible
from outside. Which path an application uses is decided by its profile.

### 4.1 Keyboard/mouse emulation — `KMJ`

For applications with no 3D support at all. Axes and buttons become keystrokes, wheel
ticks and mouse movement. `Global.xml` names the mechanism (`<KMJMechanism>3DxKMJ<`), and
`KeyboardTemplate.xml` / `KeyboardWASDTemplate.xml` show the shape: an axis is split into
halves with a `<Deadband>` and each half emits a key. This is the only place `Deadband`
appears, so **it is not a general noise filter** — it is the threshold at which an axis
counts as a keypress.

### 4.2 Legacy SDK — raw motion events

The classic 3DxWare API. The application receives axis values and button events and does
its own navigation. Profiles bind buttons to `V3DCMD_*` commands the application
implements itself (`V3DCMD_VIEW_FIT`, `V3DCMD_VIEW_TOP`, …).

### 4.3 navlib — **the driver drives the camera**

The modern path, and the interesting one. The application does not receive motion. It
exposes its own state and lets the driver compute the result:

- driver **reads** `view.affine`, `view.extents`, `view.fov`, `view.target`,
  `view.rotatable`, `model.extents`, `pivot.position`, `hit.*`, `selection.*`,
  `coordinateSystem`, and — critically — **`frame.timingSource` and `frame.time`**
- driver **writes** `view.affine` — the new camera — plus pivot, hit-test requests and
  `commands.activeCommand`

The navigation model itself is entirely the driver's: `MotionModel` (Examine, and others),
`PivotMode`, `LockHorizon`, `LockSketchPlane`, `FirstPersonEaseOut`, stored per
application in `%APPDATA%\...\3DxWare\navlib\<App>.user.config`. ✅

Two consequences worth stating plainly:

- **`model.extents` drives automatic speed scaling.** Navigation speed is proportional to
  the size of what you are looking at. A client that ignores this will feel wrong on every
  model that is not the size the constants were tuned for — and wrong *differently* per
  model, which reads as "the speed setting does nothing".
- **`view.rotatable` is the application's veto.** It is what surfaces in `LCDCfg.xml` as
  `<Rotation>`, and it is why that field moves on its own inside Onshape.

### 4.4 3DxNLServer — navlib over a socket

Browser CAD. The same property vocabulary as 4.3, carried over WAMP v1 on a loopback TLS
WebSocket. The first-party client (`3DconnexionJS`) confirms the division of labour: its
`onMotion` handler only fires `onStartMotion`/`onStopMotion` callbacks, and its
`clientFnRead` / `clientFnUpdate` tables are pure getters and setters. **There is no
navigation math in the client at all.** ✅

---

## 5. Speed ✅

There is no single speed value. Six things compose, and they live in two different places.

### 5.1 The per-application `<Settings>` block

```xml
<Settings>
  <ResponseCurve>1.7</ResponseCurve>   <!-- non-linearity, NOT 1.0 by default -->
  <ScaleX>1.4</ScaleX>                  <!-- per-axis translation gain -->
  <ScaleY>1.4</ScaleY>
  <ScaleZ>1.4</ScaleZ>
  <ScaleRx>0.7</ScaleRx>                <!-- per-axis rotation gain -->
  <ScaleRy>0.7</ScaleRy>
  <ScaleRz>0.7</ScaleRz>
  <OverallScale>1.20</OverallScale>     <!-- the user's speed slider -->
</Settings>
```

That example is SolidWorks' shipped profile plus a user `OverallScale`: translation boosted
40%, rotation cut 30%.

**`ResponseCurve` is the one that will bite you.** Values across the 286 shipped profiles:

| Value | Profiles | Which |
|---|---|---|
| **1.7** | 107 | virtually every real CAD application |
| 1.0 | 19 | browsers, the desktop, non-3D shells |
| 2.75 | 3 | CATIA, DELMIA, ENOVIA |
| 2.0 | 1 | 3DEXPERIENCE |

So **the default is not linear.** A client applying linear scaling is twitchy near centre
and short of travel at full deflection, no matter how the gain is tuned — the shape is
wrong, not just the magnitude. The exponent form consistent with these values is

```
out = sign(v) · (|v| / vmax)^curve · vmax · axisScale · overallScale
```

⚠️ The exponent interpretation is inferred from the value distribution and from how the
curve behaves in use; the driver's exact arithmetic was not recovered. Treat 1.7 as
"strongly expo" and tune against the Windows feel rather than trusting the formula.

### 5.2 The per-axis `AxisBank`

Independently of the above, each axis has an entry with its own `<Scale>`, `<Reversed>`,
`<Enabled>` and input/output ranges:

```xml
<Axis>
  <Enabled>true</Enabled>
  <Input><ActionID>HIDMultiAxis_Rz</ActionID><Min>-512</Min><Max>511</Max></Input>
  <Output><ActionID>HIDMultiAxis_Rz</ActionID><Min>-512.0</Min><Max>511.0</Max>
          <Scale>1.68</Scale><Reversed>false</Reversed></Output>
</Axis>
```

The `Input`/`Output` `ActionID` pair is also **where axis remapping lives** — swapping them
swaps axes, which is how the KMJ templates redirect Z into keystrokes.

### 5.3 The range trap ⚠️

**The config says `±512`. The device reports `±350`.** Confirmed from the HID capability
data: `logical[-350..350] physical[-1400..1400]`. The `±512` in every `AxisBank` is the
driver's own normalisation domain, not the device's range.

Assume `±512` when normalising real reports and everything comes out at 68% of the
intended speed, uniformly — which is exactly the shape of complaint "Linux is slower and
the slider doesn't fix it". Normalise against **350**.

(`OverallScale` of `0.68` does appear in five shipped profiles, and 350/512 = 0.6836. The
five are all browsers — Chrome, Firefox, two embedded web views, a web viewer — so this is
much more likely a deliberate "slow web viewers down" than anything to do with the range.
Noted only so the coincidence does not mislead.)

### 5.4 Automatic scaling from model size

See §4.3. On the navlib path, `model.extents` scales navigation so that a large assembly
and a single bolt feel the same. This is not in any config file and cannot be replicated
without the application's bounding box.

### 5.5 Where the numbers actually are

| Setting | File |
|---|---|
| Speed slider, per app | `%APPDATA%\...\Cfg\<App>.xml` → `<Settings><OverallScale>` |
| Per-axis sensitivity, reversal | same file → `<AxisBank><Axis><Output><Scale>`/`<Reversed>` |
| Response curve, per-axis gains | shipped `<App>.xml` → `<Settings>` |
| Navigation model, pivot, horizon | `%APPDATA%\...\navlib\<App>.user.config` |
| LCD brightness | `%APPDATA%\...\Cfg\Global.xml` → `<Devices><Device><Settings><LCDIntensity>` |

Note what is **not** there: no global speed. Speed is per application, always.

---

## 6. Why Windows is smooth and Linux jitters ✅⚠️

The device sends absolute displacement at ~62 Hz and stops when centred. A renderer draws
at 60 Hz, or 144, or whatever vsync gives it. Those two clocks are unrelated, and the whole
difference between the two platforms is what sits between them.

**What 3DxWare does:** it never hands the application motion at all on the navlib path. It
reads the application's **frame clock** (`frame.timingSource`, `frame.time`), integrates
displacement against *that* timebase, and writes back a finished camera matrix once per
frame. The application's render loop and the camera updates are the same clock by
construction, so there is nothing to beat against.

**What a naive client does:** applies each HID report to the camera as it arrives. Now
camera updates land on the *report* clock while frames land on the *vsync* clock. Two
independent ~60 Hz sources give a slow beat — some frames get two updates, some none —
which is seen as jitter even though every individual value is correct. Report arrival is
also quantised by USB polling and hidraw wakeup scheduling, adding a millisecond or two of
its own.

Three failure modes, in the order they are worth checking:

1. **Integrating on the report clock instead of the frame clock.** The big one. Fix:
   keep the latest displacement in a variable that the HID thread overwrites, and consume
   it from the render loop, scaling by that frame's *actual* elapsed time. Never advance
   the camera from the input callback.
2. **Treating silence as zero.** The device stops transmitting when centred; if the client
   decays to zero on a gap it will stutter whenever a report is late. Hold the last value
   and wait for the explicit all-zero report.
3. **Per-report accumulation without dt.** Applying a fixed step per report makes speed a
   function of report rate, so any scheduling hiccup changes the distance travelled.

`tools/SmeMotion.exe` measures the arrival distribution so this can be settled rather than
argued about:

```bash
cd tools && ./SmeMotion.exe 30 --csv motion.csv
```

Push the puck continuously for the whole window.

### Measured on Windows ✅

30 s of sustained motion, 1598 motion reports, 1561 usable intervals:

| | |
|---|---|
| median | **16.000 ms → 62.50 Hz** |
| interquartile range | 15.946 – 16.049 ms (**spread 0.103 ms**) |
| relative jitter | **0.64 %** of the median |
| p95 / p99 | 16.168 / 16.329 ms |
| within ±0.5 ms of 16 ms | **96.6 %** of arrivals (1508 / 1561) |
| stragglers over 24 ms | **1** |

**The device's cadence is essentially perfect** — a 16.000 ms period held to a tenth of a
millisecond across half a minute. Nothing at the device or USB layer can account for
jitter in a client, which settles the question: on Linux it is being introduced by the
client's own integration, and failure mode (1) above is the place to look.

The single straggler was a 784.7 ms gap while the puck was still displaced. It is most
likely the probe's own fault rather than the device's: the version used for this capture
cancelled and re-issued its pending read every 250 ms in order to stay interruptible, and
a cancelled read discards a report the device has already queued. That has since been
fixed — the read is now waited on rather than cancelled — so a re-run should show no
stragglers at all. Either way it does not affect the conclusion, since the median and the
interquartile spread are unmoved by one sample.

Worth noting that this is also why the tool reports the median and IQR rather than the
mean and standard deviation: that one gap alone took the standard deviation to 118 % of
the mean while 97 % of arrivals were within half a millisecond of each other. A naive
summary of this data would have concluded the opposite of the truth.

Run the same measurement on Linux and compare. If Linux is also tight — and it should be,
since 16 ms is the device's own pacing — then the unevenness is entirely in what the client
does with the reports, not in when they arrive.

---

## 7. What a Linux client has to reimplement

Roughly in order of how much of the Windows feel each one buys back:

| | Effort | Notes |
|---|---|---|
| Frame-clock integration (§6) | small | Biggest single win. Architectural, not a tuning problem. |
| Normalise against ±350, not ±512 (§5.3) | trivial | Uniform 68% speed error otherwise. |
| `ResponseCurve` ≈ 1.7 (§5.1) | small | Without it the response *shape* is wrong at every gain. |
| Per-axis and overall scale (§5.1–5.2) | small | Read straight out of the profile XML. |
| Rotation lock, host-side (§5.3 of the protocol ref) | small | Nothing to send to the device. |
| Profile/bank resolution (§2) | medium | `tools/lcd_bindings.py` already does it. |
| Auto speed from model extents (§5.4) | medium | Needs the application's bounding box. |
| Navigation models — Examine, pivot, horizon lock (§4.3) | large | Entirely 3Dconnexion's; nothing to copy from. |
| The LCD | large | Separate problem; see the protocol reference and the shim. |

`spacenavd` covers HID parsing but none of the above — it is a transport, not a
reimplementation of the driver.

---

## 8. Honest gaps

- **The Windows report cadence is now measured** (§6) and is effectively perfect, which
  rules the device out. What remains architectural is the claim about *how* 3DxWare
  consumes that cadence — the frame-clock integration — which is read from the navlib
  property vocabulary and the first-party client, not from the driver's own code.
- **The response-curve arithmetic is inferred** (§5.1), from the distribution of shipped
  values, not recovered from the binary.
- **`3DxProfileServer` was not investigated** beyond noting that it runs twice and appears
  in no configuration file.
- **Internal IPC between `3DxNLServer` and `3DxService` was never examined.**
- **The navigation models are a black box.** "Examine" is a name, not a specification.
- Whether `<Rotation>` is exactly navlib's `view.rotatable` is a strong correlation, not a
  confirmed identity.
