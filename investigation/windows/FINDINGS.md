# 3DxWare Windows capture — findings

Ground-truth capture of the real 3DxWare/3DxService driver talking to Onshape over the
loopback WAMP WebSocket, done live on Windows with a SpaceMouse Enterprise. Every claim below
quotes the actual frames/files in `captures/`. Raw data committed alongside.

Capture method: Chrome DevTools Protocol frame log (`capture-wamp.mjs`) attached to a dedicated
debug Chrome (throwaway profile, port 9222), driving the *real* driver. No reboot, no USBPcap,
no proxy. Gestures/buttons were performed by the human at the device on cue; each gesture was
sliced out of the master log (`captures/wamp-frames.jsonl`) into its own `wamp-<gesture>.jsonl`.

> Note on the master log: the first run accidentally left **two** capturer processes appending
> to one file (every frame doubled). That data was discarded; all files here are from a single
> clean capturer (verified: `sort | uniq -c` shows every line unique). See
> `scratchpad/doubled/` note in the session — not committed.

## Environment

- **Windows version:** Windows 11 Pro 10.0.26200.
- **3DxWare / 3DxService version:** Nl-Proxy/WebSocket server `1.5.0.21893` (from `nlproxy.json`
  and the WELCOME frame `"Nl-Proxy v1.5.0.21893 © 2000-2025 3Dconnexion"`); profile
  `<DriverVersion>17.9.13.2949</DriverVersion>` (`Onshape.user.profile.xml:14`).
- **Device firmware / serial** (`3DxServiceState.xml` DeviceInfoList): SpaceMouse Enterprise,
  `<VendorID>256f</VendorID> <ProductID>c633</ProductID> <FirmwareVersion>4.42</FirmwareVersion>
  <SerialNumber>K4424471237</SerialNumber>`.
- **Chrome version:** 152.0.7977.65. **Onshape document type used:** Part Studio (+ a Sketch
  inside it) and an Assembly (for the `ActionSet` transition).
- **Factory defaults or user-customized?** **User-customized** (flagged). Evidence:
  `Onshape.user.profile.xml` has `<LastChange><Tool>3DxService.exe</Tool>…<Date>2026:8:2:18:10:14…</Date>`
  and a `Part Studio` ButtonBank rebinding **V3DK_12→revolve, V3DK_7→macro(key 11), V3DK_6→ruledSurface**.
  The **factory** shipped defaults are read separately from `Onshape.factory.xml`
  (`C:\Program Files\3Dconnexion\3DxWare\3DxWinCore\Cfg\Onshape.xml`, 146 KB).

## A1 — Discovery

- **`nlproxy.json` contents:** `{ "port" : 8182, "version" : "1.5.0.21893" }`.
- **WebSocket port returned:** `8182` (WS observed at `wss://127.51.68.120:8182/`, subprotocol `wamp`).
- **`Access-Control-Allow-Origin`:** `https://cad.onshape.com` (exact echo of the `Origin` sent).
  Full headers in `captures/nlproxy.headers.txt`; also `Server: 3DxNLServer`,
  `X-Content-Type-Options: nosniff`, `Cache-Control: no-cache`.
- **TLS caveat:** none. Plain `curl.exe --ssl-no-revoke` returned **exit 0 with no `-k`** — the
  installer's CA is in the machine trust store as assumed. (`--ssl-no-revoke` only skips the
  CRL/OCSP online check on loopback; the chain itself validated.)

## Q1 — Absolute or incremental `view.affine`? (headline)

**ABSOLUTE.** Each `view.affine` is a full camera-to-world pose; consecutive values drift
smoothly and travel far from identity — they are not deltas.

5 consecutive updates from the slow pure-pan (`wamp-panX.jsonl`; matrix is the 16-float
column-major camera-to-world, translation = elements [12..14]):

```
t=1141.1969  [0.70710678,0.70710678,1.06e-9,0, -0.40824828,0.40824828,0.81649657,0, 0.57735027,-0.57735027,0.57735027,0, 0.08434794,-0.10806485,0.09630639,1]
t=1141.2254  … translation 0.08433098,-0.10808180,0.09630639 …
t=1141.2418  … translation 0.08431393,-0.10809886,0.09630639 …
t=1141.2581  … translation 0.08429728,-0.10811551,0.09630639 …
t=1141.2761  … translation 0.08428003,-0.10813276,0.09630639 …
```

The **rotation 3×3 is constant** through the whole pan (a fixed isometric view) while the
**translation column slides**; over the full gesture it travels
`[0.0843,-0.1081,0.0963] → [-1.3921,-1.1375,0.0802]` (a ~1.8 m world-space excursion). That is
only possible if each matrix is an absolute world pose. The yaw gesture (`wamp-yaw.jsonl`) shows
the complementary case: the rotation columns evolve through orthonormal rotation matrices while
translation holds ~constant. **Classification: absolute pose, never incremental.**

- **Cross-check vs SDK docs (Part E):** the navlib SDK is **not installed** on this machine
  (only the runtime driver + device PDFs). navlib's documented contract is nonetheless that
  `view.affine` is the camera's **pose** (position+orientation in model space), consistent with
  what we observed. See `captures/sdk-notes/README-sdk-absence.txt`.

## Q2 — Cadence

The rate is the **browser's `requestAnimationFrame` (~60 Hz), pulled by the app** — not a fixed
125/1000 Hz driver push and not the ~62 Hz HID rate.

The loop is browser-driven: each animation frame the browser sends
`3dx_rpc:update {"frame":{"time":T}}` and the driver answers with one camera update. The
`frame.time` values are ~16.7 ms apart:

```
52873.2 → 52889.9 → 52906.6 → 52923.4   (Δ ≈ 16.7 ms)
```

Measured `view.affine` inter-frame intervals (`analyze.mjs affine wamp-panX.jsonl`, 313 updates):

```
median dt = 16.67 ms  → 60.0 Hz
mean   dt = 17.13 ms  → 58.4 Hz
```

Recall-view animation (`wamp-loadview.jsonl`, 209 updates): median **16.72 ms (59.8 Hz)**. It is
a fixed ~60 Hz **only because the display is 60 Hz**; the driver emits exactly one pose per frame
the browser asks for. Not bursty; gaps only appear when the browser throttles rAF (tab blur).

## Q3 — Gesture bracketing

One `motion=true` opens the gesture and one `motion=false` closes it; **inside, every single
`view.affine` update is wrapped in its own transaction** (open = an incrementing id, close = 0).
It is *not* one transaction spanning the gesture.

Opening (verbatim, `wamp-panX.jsonl`):

```
self:read  selection.empty            → true
self:read  view.perspective           → false          (orthographic)
self:read  view.affine                → [<current pose>]
self:read  view.target                → [0.0676,-0.0912,0.0796]
self:update hit.selectionOnly = false
self:read  view.constructionPlane     → null
self:read  view.rotatable             → ERROR "unknown property"
self:read  view.extents               → [<ortho bbox>]
self:update motion = true                               ← gesture begins
self:update pivot.visible = true
```

Per-frame loop (repeats at 60 Hz):

```
(browser) 3dx_rpc:update {"frame":{"time":52889.9}}
self:update transaction = 1            ← open (id increments 1,2,3,…)
self:update view.target = […]          → ERROR "unknown property"  (driver tries, Onshape rejects)
self:update view.affine = […]          ← the new pose
self:update transaction = 0            ← close
```

Closing (verbatim tail):

```
self:update pivot.visible = false
self:update motion = false                              ← gesture ends
self:read   model.extents
self:update pivot.position = [0,-0.0237,0.01195]
(browser) 3dx_rpc:update {"focus":false}
```

Note: some frames carry `transaction N … transaction 0` with **no** `view.affine` (a tick where
the pose didn't change). So the transaction wraps *each* attempted update individually.

## Q4 — Convention

- **`rowMajorOrder`** announced in the create frame:
  `[2,…,"3dx_rpc:create","3dconnexion:3dcontroller",…,{"version":0.6,"name":"Onshape","rowMajorOrder":false}]`
  → **`rowMajorOrder = false`**.
- **Storage:** the 16-float array is therefore **column-major**. The translation lands in
  elements [12],[13],[14] (the 4th column), which is where a column-major 4×4's translation
  lives — consistent, and it is the value that slides during a pan.
- **Orientation:** **camera-to-world** (the camera's pose in world space). Proof: element [12..14]
  equals the camera position and moves *with* the puck; a world-to-camera (view) matrix would not
  carry the camera position in its last column. The rotation block during the iso view is the
  camera basis expressed in world axes.
- **Coordinate system:** the driver reads `coordinateSystem` →
  `[1,0,0,0, 0,0,-1,0, 0,1,0,0, 0,0,0,1]` (column-major; det = +1, right-handed) — the mapping
  from navlib's Y-up frame to Onshape's Z-up. `views.front` → `[1,0,0,0, 0,0,1,0, 0,-1,0,0, 0,0,0,1]`.

## Q5 — self:read polling

Reads issued **at each gesture/command start** (not continuously — idle is silent; see below).
Distinct `self:read` properties across all captures, with counts:

```
view.affine 87   selection.empty 84   view.perspective 46   view.extents 46
model.extents 46 view.rotatable 45*   view.constructionPlane 45   view.target 44
hit.lookat 8     views.front 2        model.unitsToMeters 2*      coordinateSystem 2
   (* view.rotatable and model.unitsToMeters always return ERROR "unknown property" in Onshape)
```

- **Order at gesture start:** `selection.empty, view.perspective, view.affine, view.target`,
  (set `hit.selectionOnly`), `view.constructionPlane, view.rotatable(err), view.extents`, then
  `motion=true`. On a save-view it additionally reads `coordinateSystem, views.front,
  model.extents, model.unitsToMeters(err)`.
- **Mid-gesture reads:** none of the camera during motion (the driver *writes* the pose; it does
  not re-read it per frame). `model.extents` is re-read at gesture **end**.
- **Idle:** **completely silent** — 0 frames in 2 s with hands off (measured). The driver only
  talks during interaction; there is no idle poll.
- **Properties the Linux client does NOT currently read** but Windows does: `selection.empty`,
  `view.perspective`, `view.constructionPlane`, `view.rotatable`(probe), `coordinateSystem`,
  `views.front`, `hit.*`, `model.unitsToMeters`(probe).

## Q6 — Pivot / hit-test

Yes — an **AutoPivot hit-test runs at gesture start** (matches Cfg `AutoPivot=true`,
`PivotVisibility=ShowMovingPivot`). Sequence (verbatim, master log):

```
self:update hit.selectionOnly = false
self:update hit.aperture    = 0.07023419819143857
self:update hit.direction   = [-0.3880162468,0.7803515368,-0.4904027574]
self:update hit.lookfrom    = [0.0685287594,-0.1258161498,0.0931746530]
self:read   hit.lookat                                   ← driver reads the intersection
```

The returned `hit.lookat` becomes the pivot: `self:update pivot.position = [0,-0.0237,0.01195]`.
`pivot.visible` is set **true** right after `motion=true` and **false** just before
`motion=false` (so the pivot marker shows only while moving — the "ShowMovingPivot" setting).

## Q7 — Speed / scale

- **`model.extents`** (meters, `[minX,minY,minZ,maxX,maxY,maxZ]`):
  `[-0.1179,-0.0474,-0.0071, 0.1179, 0.0, 0.0310]` → model bbox ≈ 0.236 × 0.047 × 0.038 m,
  diagonal ≈ **0.243 m**.
- **`view.extents`** (ortho frustum, same 6-tuple):
  `[-0.17944,-0.08802,-0.26321, 0.17944,0.08802,-0.02901]` → frustum ≈ 0.359 (w) × 0.176 (h) × 0.234 (d).
- **Camera translation for the pan deflection:** ≈ 1.8 m of world-space travel over ≈ 5.2 s of a
  *gentle steady* push ≈ **0.35 m/s**, i.e. ≈ **1.4 model-diagonals / second** at that deflection.
  (Rough — human deflection wasn't instrumented; use as an order-of-magnitude anchor.)
- **Profile scale:** `Onshape.user.profile.xml` → `<Settings><OverallScale>1.20</OverallScale>`
  and the **Rz axis** `<Output><Scale>1.6800</Scale>` (all other axes default; Rx/Ry = 1.0). The
  harvested `Rz=1.68` assumption is **confirmed exactly**. Zoom is orthographic and animates
  **`view.extents` every frame** (not just camera distance) — `wamp-zoom.jsonl` shows both the
  affine translation along the view axis and per-frame `view.extents` shrinking.

## Q8 — Button → wire-code table

**Key correction:** `events.keyPress`/`events.keyRelease` is **NEVER sent** to Onshape — grep of
every capture returns nothing. The README's premise (buttons emit integer keyPress codes) is
**false for Onshape**. Buttons resolve to one of four behaviours:

| Class | Wire behaviour | Confirmed by |
|---|---|---|
| **Command** (numbered 1–12, the two menu keys) | `commands.activeCommand "<AppCmdID>"` then `""` | key "1" → `activeCommand:"newSketch"` |
| **Navigation** (Fit, Top/Left/Right/Front/Bottom/Back, Roll CW/CCW, ISO1/2, View-recall) | driver **animates the camera** via `motion`+`transaction`+`view.affine` (+`view.extents`/`view.target`); **no command** | Fit, the 5 view keys, Recall each streamed ~38 affines, `cmds=[]` |
| **Pie-menu / driver UI** (Menu = `V3DK_MENU`; `V3DK_MENU_1/2`→RadialMenu) | opens the local `3DxPieMenus` overlay; only `focus` toggle + internal `settings.changed` | Menu press = 6 frames, no command |
| **Modifier / OS key** (Esc, Alt, Shift, Ctrl, Enter, Tab, Space, Delete; macro-bound keys) | injected as OS keystrokes — **nothing on the WAMP wire** | Enter/Space/Tab/Delete/Esc = only `focus` toggles |
| **Lock** (rotation/horizon lock) | driver-side setting + LED; `settings.changed 9`, no command | Lock press = 4 frames, LED lit, LCD unchanged |

So the "wire code" for a command button is the **`AppCmdID` string** from the profile, not an
integer. Physical-position → `V3DK_*` symbol is the standard Enterprise layout (see
`SpaceMouse-Enterprise-Protocol.md`); `V3DK_*` → command is per-mode in the profile (Q10).

| Physical key | events.keyPress code | commands.activeCommand id | nothing on wire? |
|---|---|---|---|
| Menu (`V3DK_MENU`) | — (never) | — (opens pie menu) | ✔ only focus + settings.changed |
| Fit (`V3DK_FIT`) | — | — | ✔ camera animation instead |
| 1 … 12 (`V3DK_1..12`) | — | the mode's `AppCmdID` (e.g. `newSketch`, `extrude`, `revolve`, …) | no — sends activeCommand |
| Top/Left/Right/Front/Bottom/Back | — | — | ✔ camera animation |
| Roll CW / Roll CCW | — | — | ✔ camera animation |
| ISO1 / ISO2 | — | — | ✔ camera animation |
| Esc / Alt / Shift / Ctrl | — | — | ✔ OS keystroke only |
| Rotation/Horizon Lock | — | — | ✔ driver setting + LED |
| Enter / Delete / Tab / Space | — | — | ✔ OS keystroke / unbound |
| View 1/2/3 (recall) | — | — | ✔ camera animation to stored pose |
| Save-view 1/2/3 | — | — | ✔ driver snapshots view (reads only) |

## Q9 — Extended keys

- **Wire behaviour of keys 11/12, View*, Save-view*, Enter, Delete, Tab, Space:** as above —
  Enter/Space/Tab/Delete produce **no command** (only `focus` toggles); View-recall and
  Save-view are **driver-side** (recall = camera animation; save = a read-only snapshot of
  `view.affine`+`view.target`+`view.extents`+`coordinateSystem`+`views.front`+`model.extents`).
  Keys **11/12** *are* command buttons in the factory Onshape banks (see Q10), sending
  `activeCommand`.
- **Profile bindings:** in the factory `Onshape.xml`, e.g. **Part Studio** `V3DK_11→booleanBodies`,
  `V3DK_12→splitPart`; **Sketch** `V3DK_11→PERPENDICULAR`, `V3DK_12→PARALLEL`; **Assembly**
  `V3DK_11→load_FORCE`, `V3DK_12→load_MOMENT`. Enter/Tab/Space/Delete have no binding in the
  Onshape profile (fall through to OS). Save/recall-view and Lock are handled by the driver core,
  not the app profile.

## Q10 — Shipped Onshape defaults

Factory `Onshape.xml` ships one ButtonBank per **ActionSet**: **Sketch, Part Studio, Assembly,
Render Studio** (plus `V2DK_RADIALMENU` variants). Verbatim (factory, not this machine's edits):

```
Part Studio: V3DK_1→newSketch  V3DK_4→cPlane  V3DK_5→offsetSurface  V3DK_6→ruledSurface
             V3DK_7→revolve    V3DK_8→extrude V3DK_10→chamfer       V3DK_11→booleanBodies
             V3DK_12→splitPart V3DK_9→Macro    V3DK_2/3→RadialMenu   V3DK_MENU_1/2→RadialMenu
Sketch:      V3DK_1→DIMENSION  V3DK_4→extrude V3DK_5→revolve V3DK_6→CONCENTRIC V3DK_7→CIRCLE_CENTER_RADIUS
             V3DK_8→LINESEGMENT V3DK_9→TRIM V3DK_10→FILLET V3DK_11→PERPENDICULAR V3DK_12→PARALLEL
Assembly:    V3DK_1→insertPartOrAssembly V3DK_4→mateConnector V3DK_5→createInContextPartStudio
             V3DK_6→geometryMate_TANGENT V3DK_7→mate_FASTENED V3DK_8→mate_REVOLUTE V3DK_9→mate_BALL
             V3DK_10→mate_PARALLEL V3DK_11→load_FORCE V3DK_12→load_MOMENT
Render Studio: V3DK_1→ID_INSERT V3DK_2→ID_RENDER_SCENE V3DK_3→ID_TRANSFORM V3DK_4→ID_PROJECTOR
             V3DK_5→ID_MATCH_SCENE_PROPERTIES
```

Wire cross-check: with this machine in Part Studio, physical **1** sent `activeCommand:"newSketch"`
= factory `V3DK_1→newSketch`. (V3DK_6/7/12 on this machine are user-overridden; see Environment.)

## Cfg\Ext capture

Live triple captured while the session was up (`captures/cfg-ext/3404.83279936.{commands,images,settings}.xml`).
`settings.xml` verbatim values:

```
MotionModel=Examine   AutoPivot=true   PivotVisibility=ShowMovingPivot   LockHorizon=false
SuspendInput=false    LockTo3dviews=false   MoveObjects=false   AutokeyAnimation=false
SelectionFollower=false   FirstPersonEaseOut=600   FloorQueryRate=1   LockSketchPlane=true
ActionSet=<follows the tab>   Transport=S80   ExecutableName=3DxNLServer.exe
```

- **`ActionSet` follows the Onshape tab/mode** (proven live): pressing Key-1 (`newSketch`) →
  `ActionSet=Sketch`; exiting the sketch → `ActionSet=Part Studio`; opening an Assembly →
  `ActionSet=Assembly`. Snapshots: `settings.actionset-Sketch.xml`,
  `settings.actionset-PartStudio.xml`, `settings.actionset-Assembly.xml`. The `commands.xml`
  and `images.xml` (the catalogue + icons) are **shared across modes** — only the `ActionSet`
  setting flips; the mtime of the two big files never changes across the three states.

## What the Linux client should change

1. **view.affine absolute/incremental →** Assumption **CORRECT**. Keep sending the full absolute
   camera-to-world pose each update. Do *not* switch to deltas.
2. **cadence →** Assumption **WRONG** in spirit. Windows does **not** free-run at 125/1000 Hz; it
   emits exactly **one pose per browser animation frame (~60 Hz), pulled by the app's rAF** via
   `focus/cmd {"frame":{"time":…}}`. The Linux client should emit one `view.affine` per received
   frame tick (rate-limit to the app's frame callback), not on a fixed internal timer — this is
   almost certainly the "multi-axis feels rough" cause (integrator rate ≠ app frame rate).
3. **bracketing →** Assumption **CORRECT**: `motion=true` → per-update `transaction N…view.affine…transaction 0`
   → `motion=false`. Confirm the client wraps **each** update in its own transaction (open=incrementing
   id, close=0), and also sets `pivot.visible` true/false around motion and (harmlessly) attempts
   `view.target` each frame.
4. **convention →** `rowMajorOrder=false` → **column-major**, **camera-to-world**, translation in
   the last column, right-handed, with a `coordinateSystem` mapping Y-up↔Z-up. Ensure the client
   announces `rowMajorOrder:false` and emits column-major camera-to-world (not view/world-to-camera).
5. **reads →** Broaden the opening read set to include `selection.empty`, `view.perspective`,
   `view.constructionPlane`, and reply to `view.rotatable`/`model.unitsToMeters` with an error
   (as Onshape's own controller does — the driver probes them). Re-read `model.extents` at gesture
   end. Do **not** poll at idle.
6. **pivot →** Implement the AutoPivot hit-test at gesture start: set `hit.selectionOnly/aperture/
   direction/lookfrom`, read `hit.lookat`, set `pivot.position` from it, and toggle `pivot.visible`
   with motion (honour `AutoPivot`/`PivotVisibility=ShowMovingPivot`).
7. **speed →** Keep `OverallScale=1.20`, `Rz Scale=1.68`. Model diagonal ≈ 0.24 m gave ≈ 1.4
   diagonals/s at a gentle deflection. Treat **zoom as orthographic**: animate `view.extents` per
   frame (Onshape reports `view.perspective=false`), not only camera distance.
8. **button codes →** Assumption **WRONG**: Onshape never receives `events.keyPress`. Command
   buttons send `commands.activeCommand "<AppCmdID>"` (then `""`); the `AppCmdID` strings come from
   the per-ActionSet ButtonBank in the profile. The client's V3DK→keyPress integer map is
   irrelevant to Onshape and should be replaced by V3DK→`activeCommand` string per ActionSet.
9. **extended keys →** View/roll/ISO/Fit/recall are **driver-side camera animations** (send no
   command); Save-view is a driver-side read-only snapshot; Menu opens the pie menu; Lock is a
   driver setting+LED; Esc/Alt/Shift/Ctrl/Enter/Tab/Space/Delete are OS keystrokes. Only the
   numbered/menu command buttons touch the WAMP wire.
10. **defaults →** Ship the factory per-ActionSet banks above (Sketch/Part Studio/Assembly/Render
    Studio) as the default Onshape mapping, keyed by the live `ActionSet` value (which follows the
    tab). Load `commands.xml`/`images.xml` once per session; switch the active bank on `ActionSet`.
