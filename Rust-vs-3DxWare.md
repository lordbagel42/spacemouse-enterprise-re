# The Rust core vs. native 3DxWare

3Dconnexion's Windows/Mac software is a distributed system of ~15 processes around one
core (`3DxService.exe`), plus a large satellite galaxy — NLServer, PieMenus, VirtualLCD,
SmartUi, Numpad, Home, Trainer, Manuals, Upload, DFU, Pair. The Rust workspace in this
repo reimplements the **input-relevant** part of that for Linux and deliberately ignores
the rest.

This document is a feature-by-feature comparison: how the Rust core is built, where it
matches the native driver, where it diverges on purpose, where it is genuinely better, and
where the gaps are. For the wire protocol see
[`SpaceMouse-Enterprise-Protocol.md`](SpaceMouse-Enterprise-Protocol.md); for how the native
software is structured see [`3DxWare-Architecture.md`](3DxWare-Architecture.md); for the
browser transport see [`Onshape-3DxWare-Protocol.md`](Onshape-3DxWare-Protocol.md).

**Legend.** ✅ parity · ➕ Rust does something native doesn't · ⚠️ divergence or gap.

---

## 1. What the Rust core is

Native cuts the world so that **only `3DxService` matters for input**; the Rust project
takes the same cut and collapses the input core into four crates, plus `3DxNLServer` where
it wants browser CAD.

| Rust crate | Replaces (native) | Role |
|---|---|---|
| `crates/spacemouse` | the device-owning half of `3DxService` | USB/HID transport: LCD bulk pipeline, motion/button/scan-code decode, brightness/LED/base-config. Library + `smctl` CLI. |
| `crates/nlserver` (`smnld`) | `3DxService` (motion/profiles/dispatch) **+** `3DxNLServer` | The daemon: WAMP/TLS bridge for Onshape, the Examine navigation model, motion shaping, per-app focus routing, spnav/uinput sinks, the panel driver. |
| `crates/lcd` | the LCD-rendering half of `3DxService` / `3DxVirtualLCD` | Pure `PanelModel + Theme → 640×150 RGB24`. No I/O — shared byte-for-byte by `smnld` and `smconf`. |
| `crates/smconf` | `3DxSmartUi.exe` (properties panel) | egui configurator for key→command bindings + theme, with a pixel-identical live preview. |

Two structural consequences of the reimplementation shape everything below:

- **Native's NLServer↔Service IPC becomes one process.** `smnld` merges both, so there is
  no IPC channel and no "NLServer crashes ~20 s after the service dies" failure mode.
- **`Session` (`session.rs`) is a synchronous, I/O-free protocol state machine**
  (`handle(Message) -> Vec<Message>`), the nav math (`nav/`) is pure and never sees the
  wire matrix convention, and `bin/smnld.rs` is a thin async shell + per-app router. This
  is why the daemon has 218 hardware-free protocol tests where native has none you can run.

---

## 2. Feature-by-feature

### 2.1 Device transport & LCD — near-parity

The most complete part of the reimplementation.

| Aspect | Native 3DxWare | Rust (`spacemouse`) | |
|---|---|---|---|
| LCD geometry/format | 640×150 BGR565, FB `0x2F000` (192512 B) | Same (`framebuffer.rs`, `put_px`: `((b>>3)<<11)\|((g>>2)<<5)\|(r>>3)`) | ✅ |
| Compression | `Z_FIXED` raw DEFLATE, zlib header stripped, Adler-32 kept | Same (`encode.rs`, strategy `4`), enforced by `first_deflate_block_is_never_dynamic_huffman` | ✅ |
| 512-B header, slide bit `0x04` | first frame only | `Display` tracks `sent_frame`, arms slide only on first/after reconnect | ✅ |
| Desync handling | partial frame → permanent desync, USB re-enum only | `Display` **poisons** on partial write → `Error::Desynced`; `reset()` re-enumerates | ➕ more rigorous (compile-time single-writer via `&mut self`) |
| Frame-rate limiting | ~2 fps, USB-politeness | byte budget `DEFAULT_RATE_LIMIT = 48 KiB/s` + hash-skip unchanged frames | ≈ |
| Brightness / LED | report `0x11` (0–100), output `0x04` 2-bit | identical constants (`config.rs`) | ✅ |
| Base-config sequence | `11 64` / `14 fc ff 07 1c` / `15 64` | `apply_base_configuration()` — same three writes | ✅ |
| Report `0x1D` (long-press) | configured for 16 long-press "twin" keys (never observed firing) | **silently dropped** (`_ => {}`), no host-side long-press timing | ⚠️ see §5 |
| Multi-device | 24 devices in `Base.xml` | `256f:c633` hardcoded | ⚠️ Enterprise-only |
| Firmware / DFU / pairing | `3DxDFU.exe`, `3DxPair.exe`, battery telemetry | none (reads identity `0x08` only) | ⚠️ not attempted |

Rust adds a feature-gated raw-report escape hatch (`raw.rs`,
`RiskAcknowledged::i_understand_this_may_permanently_alter_the_device()`) that catalogues
the write-only reports (`0x05/0x07/0x0B/0x19`, one suspected sensor-calibration trigger) —
a documentation/safety layer with no native analogue. ➕

### 2.2 Motion delivery paths — one of four fully, one partially, two replaced

Native has four delivery paths. How Rust maps onto them:

| Native path | What it does | Rust |
|---|---|---|
| **navlib (S80)** — driver drives the camera | modern desktop CAD | ⚠️ the **model** is implemented (Examine), but **only over the Onshape socket** — there is no Linux navlib SDK surface, so no in-process desktop path |
| **3DxNLServer** — navlib over WAMP | browser CAD (Onshape) | ✅ `smnld` — the core deliverable |
| **KMJ** — keyboard/mouse/joystick emulation | non-3D apps, WASD gaming templates, axis→key/mouse/wheel | ⚠️ **partial** — `uinput` does button→keystroke/macro combos; **motion-to-key/mouse/scroll does not exist** (`MotionSink::Uinput` = buttons only) |
| **Legacy SDK (MWM)** — raw motion to app | classic 3Dconnexion API | ➕ **replaced by spnav** — a spacenavd-compatible Unix socket (Blender/FreeCAD/libspnav), the Linux-native idiom |

The upshot: native's smooth "driver owns the camera" experience exists here **only for
Onshape**. Desktop 3D apps on Linux receive raw axes via spnav and do their own navigation.

### 2.3 Speed / shaping model — analogous parameters, different defaults & scope

Native composes six things across two config locations. Rust reimplements shaping as one
pure pipeline (`shaping.rs` → `nav/shape.rs`), resolved **per field**
(`[app.<class>.shaping] → [shaping.<sink>] → [shaping] → built-in`).

| Native | Rust | |
|---|---|---|
| `ResponseCurve` default **1.7** (107/286 profiles) | `curve` default **1.5** (`RESPONSE_EXP`) | ⚠️ different default exponent |
| Normalise against **±350** (not the config's ±512) | `AXIS_FULL_SCALE = 350`, physical ±1400 clamps to ±1 | ✅ |
| Per-axis `<Output><Scale>` (e.g. `Rz=1.68`) | `scale = { rz = 1.68 }` | ✅ |
| `<Reversed>` per axis | `invert = [...]` | ✅ |
| `<Enabled>` per axis | `disabled = [...]` | ✅ |
| `OverallScale` (the slider) | `speed × trim`, applied **last** | ✅ |
| Auto-speed from `model.extents` (whole-model box) | **view-relative** `motion_scale`: framed-box diagonal (ortho) / distance-to-pivot (perspective); `model.extents` used mainly for pivot fallback | ⚠️ different strategy |
| 19 named `AxisFilter_*` modes (`Dominant`, `XYOnly`, `ZoomOnly`, `TopTranslation`, …) | Dominant (latching, `1.2×` hysteresis) + rotation-lock + disabled-axes | ⚠️ common cases as a pipeline, not the full named-filter set |

The shaping order is load-bearing and documented (disable → rotation-lock → dominant →
invert → speed, so gain never changes which axis dominant picked) — a level of
specification native only implies.

### 2.4 The jitter problem — solved differently, not the same way

The architecture doc's thesis (§6) is that native is smooth because it integrates against
the **application's frame clock** (`frame.timingSource`, `frame.time`) and writes one camera
per frame, so the render loop and camera updates share a clock.

**Rust does not implement `frame.timingSource`/`frame.time` at all.** It decouples the
clocks another way (`session.rs::advance`):

- device samples (~62 Hz) only refresh a **held velocity**;
- a steady internal timer re-integrates and emits `view.affine` at `--motion-hz`
  (default **125 Hz**, `DEFAULT_MIN_EMIT_INTERVAL = 8 ms`);
- `dt` is real elapsed time, **clamped at `MAX_INTEGRATION_DT = 50 ms`**, so a scheduler
  stall yields a slight undershoot rather than a lurch;
- idle/disconnect always flush a final pose before `motion=false`.

This fixes the architecture doc's "failure mode 1" (never integrate on the report clock).
But for Onshape there is **no accessible frame clock** — it is a browser tab — so locking
to the consumer's frame clock isn't available anyway, and the fixed-rate-integrator +
`dt`-clamp is the pragmatic substitute. Rust measured native's NLServer output capped at
~49.5 Hz and deliberately runs above it. For a genuine desktop navlib app you can't do the
native trick on Linux at all, because that path doesn't exist here.

### 2.5 Navigation models — Examine only vs. a whole family

| Native | Rust |
|---|---|
| `MotionModel`: **Examine** (+ FreeCamera/Fly/TargetCamera/Helicopter/Walk via `V3DCMD_NAVMODE_*`) | **Examine only** (`nav/examine.rs`) — orbit/pan/zoom about a pivot |
| `AutoPivot`, `SelectionFollower`, `PivotVisibility` (Show/ShowMoving/Hide), `pivot.visible` | single **auto-pivot hit-test per gesture** (ray through screen centre); `pivot.visible` set true/false only |
| `LockHorizon`, `LockSketchPlane`, `FirstPersonEaseOut`, `LockTo3dviews`, `MoveObjects`, `PauseMotion`, `FloorQueryRate` | none |
| Ortho vs perspective zoom | ✅ ortho scales `view.extents` about centre, perspective dollies |

The Examine implementation is careful — re-reads `view.affine` at each gesture start to
kill teleport, object-centric axis convention verified on hardware, re-orthonormalises
every 64 steps — but it is one model where native ships six, and the
pivot-visibility/horizon/first-person machinery is absent. This is the "large effort,
nothing to copy from" item and the biggest navigation-fidelity gap.

### 2.6 Browser CAD / WAMP bridge — high fidelity, a couple of deliberate divergences

| Aspect | Native | Rust (`nlserver`) | |
|---|---|---|---|
| Transport | WAMP v1 / TLS on `127.51.68.120:8181`+`:8182` | same; refuses `wamp.2.json` (native accepts-then-ignores it) | ✅ |
| Discovery | answers on **both** ports | answers on **8181 only** (`_ws_port` unused); client asks there first | ⚠️ |
| CA trust | per-machine CA, **unconstrained** | **name-constrained** (critical `IP:127.51.68.120` + `DNS`, excludes `rfc822Name`, `serverAuth` EKU) | ➕ |
| CORS `ACAO` reflects `Origin` | yes (any page can detect you own a puck) | reproduced (documented as intentional) | ✅ |
| navlib properties read | `view.affine/extents/fov/frustum/target/rotatable/perspective`, `model.extents`, `pivot.position`, `hit.lookat`, `selection.*`, `pointer.position`, `coordinateSystem`, `frame.timingSource/time` | subset: `view.affine/extents/target/perspective`, `model.extents`, `hit.lookat` | ⚠️ no `view.fov/rotatable/frustum`, `selection.*`, `coordinateSystem`, `frame.*` |
| navlib properties written | `motion`, `transaction`, `view.affine`, `pivot.*`, `hit.*`, `commands.activeCommand`, `events.key*`, `settings.changed` | all of these **except `settings.changed`** (a live log caught Onshape rejecting all 46 with CALLERROR) | ✅ / ⚠️ |
| Command catalogue + SVG icons over the wire | `commands.tree` / `images` / `commands.activeSet` | captured, flattened (`Catalogue::from_tree`), persisted atomically, hot-served to the panel | ✅ |
| Onshape Drawings (separate app identity) | own profile | not handled | ⚠️ |
| Multiple viewports per connexion | supported | not handled (Onshape uses one) | ⚠️ |

`view.rotatable` is worth calling out: native surfaces it as `<Rotation>` in `LCDCfg.xml`
and uses it as the app's rotation veto. Rust doesn't read it, so the **application-driven**
rotation veto isn't honoured — only the **user's** rotation lock (§2.7).

### 2.7 Rotation lock — parity, and Rust extends it

Native: host-side, the driver zeroes rotation axes before they reach the app; state lives
in `LCDCfg.xml` `<PanZoom>`, global not per-app, no device LED/report. Rust reproduces this
exactly (`DriverState.rotation_lock`, applied in shaping step 4, global to the daemon, not
persisted) **and extends it to every sink** (Onshape *and* spnav/Blender), since shaping
sits before the sink split. ➕ Default key `V3DK_ROTATE` (usage 27 / V3DK 40), confirmed on
hardware, built-in rather than in `profiles.toml` so an `[app.*]` table can't silently kill
it. The DOM and ±speed driver keys have no default binding because a hardware sweep proved
this device has no such keys — an honesty native's generic namespace doesn't bother with.

### 2.8 Buttons/keys — the 12 function keys fully, the rest partially

- **Decode.** `0x03` 31-bit bitmap → usages 1–31 named `V3DK_MENU..MINUS`
  (`v3dk_index = usage + 13`); `0x1C` scan codes for keys 11/12+. ✅
- **Bindings.** `bindings.toml` (per-ActionSet: Onshape command id or `key:<n>` navlib
  code) + `profiles.toml` (per-app: `cmd:`/`key:combo`/`v3dk:`/`macro:`/`driver:`/`none`).
  This reproduces native's `AppCommand_*` / `KB_*` / `Macro_*` / `Driver_*` / `V3DCMD_*`
  namespaces — including **macros** (`macro:a; b` via uinput, native's `<MacroTable>`). ✅
- **Gaps.** ⚠️ The view keys (TOP/LEFT/…/ISO/ROLL) can't bind to a command (Onshape's
  catalogue has none) and their navlib codes are unknown, so only `V3DK_FIT=key:31` and
  `V3DK_MENU=key:30` ship defaults (the only two `3DconnexionJS` names by constant). Saved
  views (`VIEW_1/2/3`, `SAVE_VIEW_*`) resolve to slot names but nothing implements view
  save/restore. Keys 11/12 (`36→V3DK_11`, `37→V3DK_12`) are the Windows shim's unverified
  guess. Because `0x1D`/long-press timing is unimplemented, long-press-twin keys aren't
  separately actionable.
- Native publishes all 40 keys and 425 bindable actions from `Base.xml`; Rust exposes the
  12 function keys plus the physically-present extras it could confirm, and treats extended
  keys as momentary (no release event exists for `0x1C`).

### 2.9 LCD content & rendering — parity on the core idea, plus dark mode; minus banks/pages/menus

| Native LCD | Rust (`lcd`) | |
|---|---|---|
| Per-app command labels + icons on function keys | Onshape's own labels + SVG icons, 6×2 grid, info line (app left, ActionSet right) | ✅ |
| Icon source: 24×24 base64 PNG + 129 driver glyphs + macro table + 1416 locale strings (fallback chain) | Onshape's pushed **SVG** icons (rasterised via `resvg`); ~18% of commands have no artwork → deliberate label-only tile (raster-first gate, golden-tested) | ≈ |
| Colours from `LCDCfg.xml`, effectively fixed | **themed dark/light**, `.ini`-compatible with the Windows shim's `theme.ini`; LOCK/DOM chips, pressed states | ➕ |
| Banks / multiple pages (`sp3.lcdcfg.tiff` = 16 cached pages), slide transitions | single fixed 12-tile page; slots beyond 12 silently dropped | ⚠️ |
| Radial / pie menus (`3DxPieMenus.exe`, 4/8-button, gestures) | none | ⚠️ |
| Virtual on-screen LCD (`3DxVirtualLCD.exe`) | none (though `smnld panel --preview` renders offline) | ⚠️ |

Native shows 39 button slots in `LCDCfg.xml`; the Rust panel is scoped to the 12 numbered
function keys plus an info line. For non-Onshape apps the panel names the focused app and
shows its own bindings (plain labels, no icons) — the point being BambuStudio/Slack, which
can't drive the LCD themselves.

### 2.10 Configurator — `smconf` vs. SmartUi

`smconf` reproduces the **binding** slice of native's properties panel: ActionSet selector,
6×2 slot grid, searchable icon-illustrated command browser with a context-group filter (the
fix for the "Sketch command in an Assembly bank does nothing" footgun), fill-defaults, theme
picker, and a live preview that is **pixel-identical to the hardware by construction** (same
`lcd::render`) — a guarantee native's UI can't make structurally. ➕ It also has a driver
status bar (ports, CA, device) native's panel lacks. But it is strictly a key-binder + theme
picker: ⚠️ no motion/speed/sensitivity sliders, axis inversion, dominant/nav-mode/pivot/
horizon settings, macro editor, or per-app auto-detect UI — all of which native's
SmartUi/AdvancedSettings expose. The shaping fields exist only as hand-edited `profiles.toml`
today.

---

## 3. Where Rust is better than native

- **Name-constrained CA** — a leaked key can't sign for `google.com` or mint S/MIME;
  native's CA is unconstrained.
- **spacenavd protocol compatibility** — Blender/FreeCAD/any libspnav app just works;
  native Windows has no such ecosystem hook.
- **Native LCD theming/dark mode** built into the renderer (on Windows this needed the
  separate `SpaceMouseDarkMode` shim).
- **Correctness discipline native can't match from outside**: compile-time single-writer
  LCD, poison-on-desync, `Z_FIXED` wire-byte test, 218 hardware-free protocol tests,
  per-field config resolution, hot-reload with malformed-config resilience,
  redacted-key `Debug`.
- **Drops `settings.changed`** — matches what Onshape actually accepts.
- **No telemetry** (`3DxUpload`/`AppUsageStats` have no analogue) — a privacy improvement.
- **Higher, configurable Onshape motion rate** (125 Hz default vs. native's ~50 Hz socket cap).

---

## 4. The satellite galaxy Rust doesn't attempt

Entirely absent, by design (input parity was the goal): radial/pie menus, on-screen numpad
(`3DxNumpad`), home launcher (`3DxHome`), trainer/tutorial, manual viewer, virtual on-screen
LCD, firmware update (DFU), wireless pairing, telemetry upload, multi-device support
(24 devices → 1), the six navigation models beyond Examine, the 19 named axis filters, KMJ
motion-emulation (axis→mouse/scroll/WASD), Onshape Drawings, and the native desktop navlib
SDK path.

---

## 5. Honest gaps & fidelity risks on the Rust side

1. **No desktop navlib** — Linux 3D apps get raw axes (spnav), not driver-driven camera.
   The smooth "driver owns the camera" experience exists only for Onshape.
2. **Examine-only navigation** — no pivot-visibility / lock-horizon / lock-sketch-plane /
   first-person.
3. **Auto-speed is view-relative, not model-relative** — a deliberate divergence from
   native's `model.extents` scaling; may feel different on extreme model sizes.
4. **Response-curve default 1.5 vs. native 1.7** — the response shape is slightly softer
   out of the box.
5. **Long-press / report `0x1D` unimplemented** — long-press-twin keys not separately
   reachable.
6. **`view.rotatable` not read** — the application's rotation veto isn't honoured (only the
   user's lock).
7. **Unverified/absent key codes** — keys 11/12 mapping is a guess; view-key navlib codes
   unknown; whether Onshape even acts on codes beyond FIT/MENU is unconfirmed.
8. **uinput motion sink missing** — `motion="uinput"` is buttons-only; no puck-as-mouse.
9. **Matrix `rowMajorOrder` convention never observed on a real wire** — if transposed,
   `matrix_to_value`/`matrix_from_value` are the entire fix.
10. **Icon cache invalidation** — a re-pushed icon under an existing id serves stale pixels
    until restart.

---

## 6. Bottom line

The Rust core is a faithful, in places more rigorous reimplementation of 3DxWare's **input
core for one device and two consumers** — Onshape over WAMP, and generic Linux apps via
spnav/uinput — with the LCD and wire protocol at genuine parity and some security and
engineering improvements. It is **not** a reimplementation of 3DxWare's breadth: the six
navigation models, model-size auto-speed, KMJ motion emulation, radial menus, the on-screen
helper apps, firmware/pairing, multi-device, and the native desktop navlib SDK are all out
of scope. The single biggest experiential gap is that "the driver drives the camera" only
happens for Onshape; everywhere else on Linux the application still does its own navigation.
