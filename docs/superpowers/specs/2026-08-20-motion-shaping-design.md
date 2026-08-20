# Motion shaping and the driver keys — design

**Date:** 2026-08-20
**Status:** approved in chat, ready for planning
**Scope:** give `smnld` the half of 3Dconnexion's Properties panel that tunes how the cap
*feels* — speed, response curve, deadzone, per-axis enable and invert, dominant-axis mode and
the rotation lock — and make the hardware keys that toggle those things actually do something.

## The goal, restated from what actually matters

The per-application driver made the puck useful in every application. It did not make it feel
right in any of them, and four physical keys on the device still do nothing at all.

On Windows, the Rot key locks rotation, the Dom key restricts motion to one axis, and the `+`
and `-` keys either side of the LCD change the speed. Those are not obscure settings buried in
a dialog — they are dedicated keys the user presses mid-gesture, several times a minute. On
Linux today all four are dead, and the shaping that does exist is inconsistent and untunable.

## What is actually there today — verified, not assumed

Shaping happens in two places, differently, and is configurable in neither:

| Sink | Where shaping happens | What it does |
|---|---|---|
| **Onshape** | `session.rs:782` → `Axes::from_raw` | deadzone 0.08, expo curve 1.5, gains `K_T`/`K_R` — all `const` |
| **spnav** | `smnld.rs:1047` → `i32::from(x)` | **nothing at all**: raw counts pass straight through |
| uinput, none | — | no motion behaviour exists |

So Blender receives unshaped counts with no deadzone, on a cap that does not return to zero;
Onshape receives a feel that was hard-coded once and cannot be changed without a rebuild; and
there is no single place where "how the device feels" is decided.

The four keys are real and their codes are already settled. `v3dk_slot_name` maps a V3DK index
through `spacemouse::input::buttons::button_name(v3dk - 13)`, and that table already names
them:

| Key | HID usage | V3DK | `button_name` | Slot |
|---|---|---|---|---|
| Rot | 27 | 40 | `ROTATE` | `V3DK_ROTATE` |
| — | 28 | 41 | `PAN_ZOOM` | `V3DK_PAN_ZOOM` |
| Dom | 29 | 42 | `DOM_AXIS` | `V3DK_DOM_AXIS` |
| `+` | 30 | 43 | `PLUS` | `V3DK_PLUS` |
| `-` | 31 | 44 | `MINUS` | `V3DK_MINUS` |

This agrees with the protocol reference's §2.2 table (`27 | 40 | V3DK_ROTATE (rotations
on/off)` and `29 | 42 | dominant-axis on/off`). Nothing new needs to be discovered on hardware
to route them; they simply have no `ButtonAction` that means "change driver state".

## Architecture

```
   device (hidraw) ──► raw counts
                          │
                          ▼
              ┌───────────────────────┐
              │  Shaper               │   settings resolved for (app, sink)
              │  normalise → deadzone │   + DriverState (lock, dominant, trim)
              │  → curve → disable    │
              │  → lock → dominant    │
              │  → invert → speed     │
              └───────────────────────┘
                          │  normalised Axes
                          ├──► onshape   Axes used directly by Examine
                          ├──► spnav     Axes × AXIS_FULL_SCALE, back to counts
                          ├──► uinput    (no motion behaviour — unchanged)
                          └──► none      (nothing, deliberately — unchanged)

   Rot / Dom / + / -  ──► router ──► DriverState ──► watch ──► every Shaper
                                          └────────► LCD: LOCK / DOM chips
```

### New module: `motion`

`crates/nlserver/src/motion.rs`. Three types, no I/O, no async, no device access:

- **`MotionSettings`** — `speed: f64`, `curve: f64`, `deadzone: f64`, `invert: AxisSet`,
  `disabled: AxisSet`. What the config file resolves to for one (app, sink) pair.
- **`DriverState`** — `rotation_lock: bool`, `dominant: bool`, `speed_trim: f64`. The runtime
  toggles the hardware keys move.
- **`Shaper`** — holds a `MotionSettings`, a `DriverState` and the dominant-axis latch;
  `fn shape(&mut self, x, y, z, rx, ry, rz) -> Axes`.

`AxisSet` is a six-bool set over the axis names `tx ty tz rx ry rz`, not a `Vec<String>`, so an
invalid axis name cannot survive past parsing.

`nav/shape.rs`'s `shape_axis(raw)` becomes `shape_axis(raw, deadzone, curve)`. `DEADZONE` and
`RESPONSE_EXP` stay exactly as they are and become the documented defaults, so the existing
Onshape feel is reproduced bit-for-bit when nothing is configured. `nav/` continues to mean
camera mathematics; driver *policy* is the new module, and that boundary is the reason for a
new file rather than more constants in `nav`.

### The pipeline, in order

The order is load-bearing. Each step's position has a reason, and the reason belongs in the
doc comment next to it, because every one of these steps is individually harmless-looking and
collectively easy to get wrong.

| # | Step | Why it is here and not elsewhere |
|---|---|---|
| 1 | normalise `raw / AXIS_FULL_SCALE`, clamp to ±1 | The logical range is ±350 but the physical range is ±1400; without the clamp a hard shove yields four times the intended speed. Existing behaviour, preserved. |
| 2 | deadzone, then curve | The cap does not return to exactly zero, so this must happen before anything reads a magnitude. |
| 3 | zero every axis in `disabled` | **Before** dominant selection. A disabled axis that still held its magnitude could win the contest and zero the five axes the user actually wanted. |
| 4 | if `rotation_lock`, zero `rx`, `ry`, `rz` | Same reason as #3. The lock means *pan and zoom only* — which is why the Windows config spells it `<PanZoom>` (protocol reference §5.2). |
| 5 | dominant: keep the largest \|axis\|, zero the other five | After #2 every axis is normalised deflection, so comparing a translation against a rotation is apples-to-apples in the only unit the user can feel. |
| 6 | negate every axis in `invert` | A pure sign flip. It cannot disturb the magnitude contest above it, and putting it after keeps that obvious. |
| 7 | multiply all six by `speed × speed_trim` | **Last.** Anywhere earlier and it would change which axis is dominant, and change the deadzone's effective width. |

### Dominant-axis hysteresis

Naive "largest wins, every sample" flickers: two axes within a percent of each other swap the
selection at report rate, and the result is unusable. So the dominant axis is **latched**:

- The incumbent axis is replaced only when a challenger exceeds it by a factor of **1.2**.
- The latch **clears when motion returns to zero**, so each new gesture picks freshly.
- Exact ties resolve in fixed `tx, ty, tz, rx, ry, rz` order, so behaviour is deterministic
  rather than dependent on comparison order.

This is the only mutable state in `Shaper`, which is why `shape` takes `&mut self`.

## Configuration

`profiles.toml` gains shaping tables. No new file: it is already the per-application config, it
already has a loader, and it already hot-reloads through `profiles_rx`.

```toml
[shaping]                 # global defaults
speed = 1.0
curve = 1.5
deadzone = 0.08
invert = []               # e.g. ["ty", "rz"]
disabled = []
rotation_lock = false     # seeds the runtime toggle at startup
dominant = false

[shaping.spnav]           # per-sink override
curve = 1.0               # spacenavd is linear and Blender scales on top of it

[app.Blender.shaping]     # per-application override
speed = 0.7
```

**Why `shaping` and not `motion`.** A profile table already has a `motion` *key* holding the
sink name (`motion = "spnav"`). Reusing that name for a shaping *table* would put a string and
a table under one key in the same position — `[app.Blender.motion]` against
`motion = "spnav"` — which TOML cannot express and a reader could not disambiguate. Keeping
them separate also names them honestly: `motion` is *where* samples go, `shaping` is *how* they
are shaped on the way.

### Resolution

For one (app, sink) pair, **each field resolves independently**:

```
[app.<class>.shaping].<field>  →  [shaping.<sink>].<field>  →  [shaping].<field>  →  built-in
```

Per-field, not per-table, so `[app.Blender.shaping] speed = 0.7` does not silently discard the
`[shaping.spnav] curve = 1.0` that also applies to Blender. This is the single most likely thing
to be implemented as a whole-table override by accident, and it has its own test.

Built-in defaults are the bottom of the chain and nothing else: `speed 1.0`, `curve 1.5`,
`deadzone 0.08`, empty sets, both toggles false. **spnav's linear curve is not a built-in
special case** — `Profiles::starter()` writes `[shaping.spnav] curve = 1.0` into the file with
the comment explaining why. One rule, visible in the file, editable like anything else. A
built-in per-sink default would mean `[shaping] curve = 2.0` mysteriously not applying to
Blender.

### Validation

Every field is range-checked at parse time, with the error naming the offending value — the
strictness `MotionSink::from_toml_str` already sets:

| Field | Accepted | Rejected |
|---|---|---|
| `speed` | finite, `0.0 < speed <= 10.0` | zero, negative, NaN, non-numeric |
| `curve` | finite, `0.1 <= curve <= 5.0` | zero or negative (would invert or flatten the axis) |
| `deadzone` | finite, `0.0 <= deadzone < 1.0` | negative, and `1.0` or above (would kill the axis entirely) |
| `invert`, `disabled` | arrays of `tx ty tz rx ry rz` | any other string, a non-array, a non-string element |
| `rotation_lock`, `dominant` | booleans | anything else |

As with the existing loader, a malformed file leaves the previous good configuration in place.

## Ownership and wiring

The **router owns the authoritative `DriverState`** and publishes it on a `watch` channel
added alongside the three `RouterContext` already carries (`app`, `profiles`, `sink`).

- **spnav** — the router shapes the sample and multiplies back by `AXIS_FULL_SCALE` to hand
  `SpnavServer::send_motion` the counts it expects.
- **Onshape** — each `drive()` connection shapes with its own `Shaper`, replacing the
  `Axes::from_raw` call at `session.rs:782`. Concretely that `Shaper` **lives inside that
  connection's `Session`**, which `drive()` keeps current via
  `Session::set_motion_shaping(settings, state)` whenever the app, profiles or driver-state
  watch fires. Two reasons: `Session::on_motion` keeps its existing signature, so all forty of
  its existing call sites — and the 264 nlserver tests behind them — keep compiling and
  passing unchanged, which is exactly the regression proof correctness rule #8 asks for; and
  the shaper stays owned by the same object that owns the gesture it belongs to.

**Two `Shaper`s exist; exactly one is ever active,** because exactly one motion sink is ever
active. When the sink changes, `gesture_end_for_switch` already ends the gesture on the old
sink, and that zero-motion sample clears its latch. That argument is the whole reason separate
latches are correct here, and the reason there is no shared lock anywhere near the motion
path — which is the rule the per-application design doc records having been broken three times
already.

### The doubling trap

The Rot key arrives at **both** the router's `route_button` and `drive()`'s button arms. Only
the router may act on `ButtonAction::Driver`. If `drive()` also toggled, every press would
toggle twice and net to nothing — the same shape of bug as routing motion to an application
that already reads the device itself. `drive()` matches the variant explicitly and ignores it,
with a comment saying why, rather than falling through a catch-all.

## The driver actions

`ButtonAction` gains `Driver(DriverAction)`, spelled `driver:<name>` in the config:

| Spelling | Effect |
|---|---|
| `driver:rotation-lock` | toggles `DriverState::rotation_lock` |
| `driver:dominant` | toggles `DriverState::dominant` |
| `driver:speed-up` | `speed_trim × 1.25`, clamped to 4.0 |
| `driver:speed-down` | `speed_trim ÷ 1.25`, clamped to 0.1 |

Toggles fire on **press only**, not on release, or every press would toggle twice — the same
trap as the paragraph above, in a second place.

Per the approved decision, this state is **global and not persisted**: one lock for the whole
daemon, reset to the config's value on restart. There is one Rot key and one LCD chip showing
one state, so a per-application flag would make the same key report different things depending
on focus. Keeping it in memory also keeps disk writes entirely off the motion path.

### Defaults, so the keys work unconfigured — and where they must *not* go

The obvious approach is to bind the four keys in `profiles.toml`'s `[default]` table. **That
would be a bug**, and it is worth writing down why, because it is invisible until it bites.

`Profiles::for_app` (`profiles.rs:288`) is `self.apps.get(&app.class).unwrap_or(&self.default)`
— an `[app.*]` table **replaces** `[default]`, it does not merge with it. The starter config
already ships an `[app.Slack]` table. So driver keys living in `[default]` would work on the
desktop and in Chrome, then silently stop working the moment Slack took focus. A key that works
in some applications and not others, for reasons nothing in the file explains, is worse than a
key that does nothing.

Instead the four driver bindings are **built-in, at the bottom of the button resolution
chain**:

```
profile entry for the slot   →   built-in driver default
   (explicit "none" stops here,
    per resolve_button_action)
```

**`bindings.toml` is deliberately not in that chain**, unlike the chain `drive()` uses for the
twelve function keys. The router is the only actor allowed to move driver state (see the
doubling trap above) and it owns `profiles`, not `bindings` — giving it a second watch just to
consult four slots would be real complexity. And it would buy nothing: all four slots sit
outside `lcd::SLOTS_KEYS12`, `defaults::populate_defaults` only ever writes that set plus
`FIXED_KEY_DEFAULTS`, and `smconf` only edits those same slots, so nothing in this system ever
writes `V3DK_ROTATE` to `bindings.toml`. A profile entry is the supported way to override or
disable a driver key.

This is the pattern `defaults::FIXED_KEY_DEFAULTS` already established for `V3DK_FIT` and
`V3DK_MENU`: slots outside `SLOTS_KEYS12`, given a built-in value, only ever applied when that
specific slot is otherwise empty. Two properties fall out of it:

- The keys work with **no configuration at all**, in every application, which is the point.
- They remain **overridable and disableable**: an explicit `V3DK_ROTATE = "none"` in a profile
  is an existing entry, so the chain stops there and the key does nothing — the author said so.

Nothing is written into `[default]`. `Profiles::starter()` instead carries a **comment** listing
the four built-in bindings and how to override them, so they are discoverable in the file
without being fragile in it.

This is safe against automatic population: `defaults::populate_defaults` only ever touches
`SLOTS_KEYS12` and `FIXED_KEY_DEFAULTS`, so it can never bind an Onshape command over
`V3DK_ROTATE` and quietly kill the lock key.

`V3DK_PAN_ZOOM` (41) is deliberately left **unbound**: nothing has been verified about what
that key does on this unit, and guessing would be worse than a dead key the user can bind
themselves.

## The LCD

`lcd::InfoLine` gains `lock: bool` and `dominant: bool`, rendered as **LOCK** and **DOM**
chips. Deliberately the same two chips, with the same semantics, as the Windows shim settled on
in commit `0819019` — including the lesson that commit paid for:

- Chips **size to their label** with a 24px floor, rather than every box being a fixed 24px.
  `LOCK` is exactly 24px at the base text size and 31px at large; a fixed box overflows.
- The width reserved for the chip row is **summed from the same helper that draws them**, so
  reserved width and used width cannot drift apart.

`speed_trim` shows in the existing mode text (`spnav ×1.3`) and only when it is not 1.0, so it
needs no chip and costs no width in the common case.

`render_focus_panel` passes the three flags through from the watched `DriverState`.

## Correctness rules

1. **Shaping happens exactly once per sample.** One `Shaper` per sink, never two in series.
2. **Speed is applied last** — it must never change which axis is dominant.
3. **Disabled and locked axes are zeroed before dominant selection**, never after.
4. **A driver toggle fires on press only**, and is acted on by the router only.
5. **The dominant latch clears on zero motion**, so a gesture never inherits the last one's axis.
6. **No blocking work on the motion path.** `Shaper` does arithmetic and nothing else; the
   `DriverState` watch is read, never locked across a send.
7. **A malformed motion table is not fatal** — it is reported and the previous good
   configuration stands, exactly as the existing profiles loader behaves.
8. **Defaults reproduce today's Onshape feel bit-for-bit** when nothing is configured, so this
   change is invisible to a user who does not want it.
9. **The driver-key defaults are built-in, never written into `[default]`**, because an
   `[app.*]` table replaces `[default]` rather than merging with it.

## Testing

Everything below is pure and needs no hardware, no browser and no compositor.

| Layer | Test |
|---|---|
| pipeline order | A `disabled` axis never wins dominant selection; `rotation_lock` zeroes rotation and leaves translation untouched; speed applied at 4.0 does not change which axis dominant picked |
| curve/deadzone | Existing `shape_axis` tests, re-parameterised; `curve = 1.0` is linear in the post-deadzone range (half of the *remaining* travel gives exactly half output); `deadzone = 0` passes a single count through; defaults reproduce today's values exactly |
| hysteresis | A challenger at 1.0× does not steal the latch; at 1.3× it does; zero motion clears it; an exact tie picks `tx` deterministically |
| resolution | Per-field, not per-table: `[app.Blender.shaping] speed` leaves `[shaping.spnav] curve` in force; sink override beats global; built-in is last |
| validation | Unknown axis name, negative deadzone and non-numeric speed each error naming the value; a malformed file keeps the previous good config |
| actions | `driver:*` round-trips through `parse_button_action` and `to_toml_str`; an unknown `driver:` name errors rather than becoming a command id |
| the two traps | A press-and-release toggles once, not twice; `drive()` ignores `ButtonAction::Driver` |
| spnav units | `Axes × AXIS_FULL_SCALE` round-trips to the counts a shaped sample should produce |
| driver-key defaults | The four keys resolve to their driver action with an **empty** config; they still resolve when the focused app has its own `[app.*]` table (the `for_app` replace-not-merge trap); an explicit `"none"` in a profile disables one; `populate_defaults` never binds any of the four, so `bindings.toml` cannot shadow one; `V3DK_PAN_ZOOM` resolves to nothing |
| LCD | Golden renders for lock-only, dom-only, both, neither; chip row width equals the summed drawn width at all three text sizes |

## Out of scope

- **Motion to uinput** (cap as mouse or scroll wheel). A separate feature; `MotionSink::Uinput`
  keeps meaning "buttons only", as it does today.
- **Persisting the runtime toggles.** Decided against: the config file stays the single source
  of truth and restart is a predictable reset.
- **Per-axis speed.** Axes get enable and invert; magnitude is one number. 3Dconnexion's
  Advanced Settings has per-axis speed and it can be added later as six more fields, but no
  evidence says it is missed.
- **`V3DK_PAN_ZOOM`.** Unverified; left unbound rather than guessed.
- **Curve shapes other than a power function.** One exponent, as today.
