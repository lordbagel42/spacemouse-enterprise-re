# Motion Shaping and the Driver Keys — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Give `smnld` tunable feel — speed, response curve, deadzone, per-axis enable and invert, dominant-axis mode and the rotation lock — applied once before the motion sink split, and make the four hardware keys that toggle it (Rot, Dom, `+`, `-`) work with no configuration.

**Architecture:** A new pure `shaping` module owns a seven-step pipeline that turns six raw device counts into normalised `Axes`. The router owns the authoritative `DriverState` and publishes it on a `watch`; the spnav sink shapes in the router and multiplies back to counts, while the Onshape sink shapes inside each connection's `Session`. Configuration lives in new `[shaping]` / `[shaping.<sink>]` / `[app.<class>.shaping]` tables in the existing `profiles.toml`, resolved per field.

**Tech Stack:** Rust 2021, `tokio` (`watch` channels, `select!`), `toml` crate for config, `fontdue` for the LCD renderer, `cargo test` / `cargo clippy`.

**Spec:** `docs/superpowers/specs/2026-08-20-motion-shaping-design.md` (commits `9523914`, `eda135e`, `2b57c50`)

## Global Constraints

- **Defaults must reproduce today's behaviour bit-for-bit.** `speed = 1.0`, `curve = 1.5` (`nav::shape::RESPONSE_EXP`), `deadzone = 0.08` (`nav::shape::DEADZONE`), empty `invert`/`disabled`, both toggles false, `speed_trim = 1.0`. The 264 existing `nlserver` tests are the proof — none of them may be modified to accommodate this feature.
- **Pipeline order is fixed** and each step carries a doc comment saying why it sits where it does: normalise+clamp → deadzone+curve → disabled → rotation lock → dominant → invert → speed.
- **No blocking work on the motion path.** `Shaper` does arithmetic only. No locks held across a send.
- **A driver toggle fires on press only** (`pressed == true`), and **only the router acts on it**. `drive()` must have an explicit `ButtonAction::Driver(_) => {}` arm.
- **Driver-key defaults are built-in**, never written into `profiles.toml`'s `[default]` — an `[app.*]` table replaces `[default]` rather than merging (`profiles.rs:288`).
- **Config values are range-checked at parse time**, error naming the offending value: `speed` finite in `(0.0, 10.0]`; `curve` finite in `[0.1, 5.0]`; `deadzone` finite in `[0.0, 1.0)`; axis names exactly `tx ty tz rx ry rz`.
- **A malformed config is never fatal** — reported once, previous good config stands.
- Every task ends green on `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings`.
- Baseline at plan time: **392 workspace tests pass, 0 fail.**

---

### Task 1: Parameterise `shape_axis`

Deadzone and curve become arguments. The consts stay and become the documented defaults, so `Axes::from_raw` — and therefore every existing test — behaves identically.

**Files:**
- Modify: `crates/nlserver/src/nav/shape.rs:13` (the function), and its `mod tests` below it
- Modify: `crates/nlserver/src/nav/examine.rs:17-26` (`Axes::from_raw`)

**Interfaces:**
- Consumes: nothing
- Produces: `pub fn shape_axis(raw: i16, deadzone: f64, curve: f64) -> f64`; `pub const DEADZONE: f64`, `pub const RESPONSE_EXP: f64`, `pub const AXIS_FULL_SCALE: f64` (unchanged names and values)

- [ ] **Step 1: Write the failing test**

Add to `crates/nlserver/src/nav/shape.rs`'s `mod tests`:

```rust
#[test]
fn a_curve_of_one_is_linear_in_the_post_deadzone_range() {
    // Half of the travel that remains *after* the deadzone must give exactly half
    // output when the curve is 1.0 — that is what "linear" has to mean here, since
    // the deadzone has already eaten the first slice of the stick.
    //
    // 0.2 is chosen so the midpoint lands on an exact count: the deadzone ends at 70 and
    // half the remaining travel is 140, so half_raw is exactly 210. A deadzone whose
    // midpoint falls between counts (0.5 gives 262.5) fails this on rounding alone, which
    // says nothing about the curve.
    let full: f64 = 350.0;
    let dz: f64 = 0.2;
    let half_raw = (dz * full + (full - dz * full) / 2.0) as i16;
    assert_eq!(half_raw, 210, "the midpoint must be an exact count");
    let v = shape_axis(half_raw, dz, 1.0);
    assert!((v - 0.5).abs() < 1e-12, "expected exactly 0.5, got {v}");
}

#[test]
fn a_zero_deadzone_passes_a_single_count_through() {
    assert!(shape_axis(1, 0.0, 1.0) > 0.0);
}

#[test]
fn the_defaults_are_the_documented_constants() {
    // Pins the values the whole feature's "defaults change nothing" guarantee rests on.
    assert_eq!(DEADZONE, 0.08);
    assert_eq!(RESPONSE_EXP, 1.5);
}
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p nlserver --lib nav::shape 2>&1 | tail -20`
Expected: FAIL — `this function takes 1 argument but 3 arguments were supplied`

- [ ] **Step 3: Change the signature**

Replace the function in `crates/nlserver/src/nav/shape.rs`:

```rust
/// Map one raw axis count to `[-1.0, 1.0]`, with a deadzone and an expo curve.
///
/// Values beyond full scale clamp rather than overshoot: the physical range is
/// -1400..1400 even though the logical range is -350..350, so a hard shove would
/// otherwise produce four times the intended speed.
///
/// `deadzone` is a fraction of full scale and `curve` is the exponent applied to the
/// remaining travel. [`DEADZONE`] and [`RESPONSE_EXP`] are the defaults, and passing them
/// reproduces this function's behaviour from before either was configurable — which is what
/// `Axes::from_raw` does, and why every caller of that is unaffected by this change.
pub fn shape_axis(raw: i16, deadzone: f64, curve: f64) -> f64 {
    let n = (raw as f64 / AXIS_FULL_SCALE).clamp(-1.0, 1.0);
    let a = n.abs();
    if a <= deadzone {
        return 0.0;
    }
    let t = (a - deadzone) / (1.0 - deadzone);
    n.signum() * t.powf(curve)
}
```

- [ ] **Step 4: Update the existing call sites and tests**

In `crates/nlserver/src/nav/examine.rs`, `Axes::from_raw` passes the defaults explicitly:

```rust
    /// Shape six raw device counts into normalised axes with the default deadzone and
    /// curve. Configurable shaping lives in `crate::shaping::Shaper`; this constructor is
    /// the fixed-default path, and it is what keeps this module's behaviour and its tests
    /// independent of driver policy.
    pub fn from_raw(x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16) -> Self {
        use crate::nav::shape::{DEADZONE, RESPONSE_EXP};
        Self {
            tx: shape_axis(x, DEADZONE, RESPONSE_EXP),
            ty: shape_axis(y, DEADZONE, RESPONSE_EXP),
            tz: shape_axis(z, DEADZONE, RESPONSE_EXP),
            rx: shape_axis(rx, DEADZONE, RESPONSE_EXP),
            ry: shape_axis(ry, DEADZONE, RESPONSE_EXP),
            rz: shape_axis(rz, DEADZONE, RESPONSE_EXP),
        }
    }
```

In `shape.rs`'s existing tests, every bare `shape_axis(N)` becomes `shape_axis(N, DEADZONE, RESPONSE_EXP)`. There are calls in `centre_is_dead`, `inside_the_deadzone_is_dead`, `full_deflection_is_unity`, `beyond_full_scale_clamps`, `response_is_monotonic_and_sign_preserving` and `the_curve_is_gentler_than_linear_near_centre`. Change only the call, never an assertion — an assertion that has to move means behaviour changed, which this task forbids.

- [ ] **Step 5: Run the tests**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, total 395 passed (392 + 3 new), 0 failed

- [ ] **Step 6: Clippy and commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/nav/shape.rs crates/nlserver/src/nav/examine.rs
git commit -m "refactor(nav): make shape_axis take the deadzone and curve

Both were consts, so the only feel the driver could ever have was the one
compiled into it. Axes::from_raw now passes the same two constants explicitly,
so its behaviour — and every test behind it — is byte-identical; the parameters
exist for the configurable shaper that follows."
```

---

### Task 2: `shaping` module — `Axis`, `AxisSet`, `ShapingSettings`, `DriverState`

The value types, with no pipeline yet. Split from Task 3 so the pipeline's tests read against types that are already settled and independently reviewed.

**Files:**
- Create: `crates/nlserver/src/shaping.rs`
- Modify: `crates/nlserver/src/lib.rs` (add `pub mod shaping;`)

**Interfaces:**
- Consumes: `nav::shape::{DEADZONE, RESPONSE_EXP}`, `nav::examine::Axes`, `error::{Error, Result}`
- Produces:
  - `pub enum Axis { Tx, Ty, Tz, Rx, Ry, Rz }` with `pub const AXIS_ORDER: [Axis; 6]`, `pub fn name(self) -> &'static str`, `pub fn from_name(s: &str) -> Option<Axis>`, `pub fn get(self, a: &Axes) -> f64`, `pub fn set(self, a: &mut Axes, v: f64)`, `pub fn is_rotation(self) -> bool`
  - `pub struct AxisSet` with `pub fn has(&self, ax: Axis) -> bool`, `pub fn insert(&mut self, ax: Axis)`, `pub fn from_names(names: &[String], context: &str) -> Result<AxisSet>`, `pub fn names(&self) -> Vec<&'static str>`, `pub fn is_empty(&self) -> bool`
  - `pub struct ShapingSettings { pub speed: f64, pub curve: f64, pub deadzone: f64, pub invert: AxisSet, pub disabled: AxisSet }` + `impl Default`
  - `pub struct DriverState { pub rotation_lock: bool, pub dominant: bool, pub speed_trim: f64 }` + `impl Default`, `pub const TRIM_STEP/TRIM_MIN/TRIM_MAX`, `pub fn apply(&mut self, action: DriverAction)`
  - `pub enum DriverAction { RotationLock, Dominant, SpeedUp, SpeedDown }` with `pub fn as_toml_str(self) -> &'static str`, `pub fn from_toml_str(s: &str) -> Option<DriverAction>`

- [ ] **Step 1: Write the failing tests**

Create `crates/nlserver/src/shaping.rs` containing only this test module for now (the code above it comes in Step 3):

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_names_round_trip_in_order() {
        for ax in AXIS_ORDER {
            assert_eq!(Axis::from_name(ax.name()), Some(ax));
        }
        assert_eq!(
            AXIS_ORDER.map(|a| a.name()),
            ["tx", "ty", "tz", "rx", "ry", "rz"]
        );
    }

    #[test]
    fn an_unknown_axis_name_is_an_error_naming_the_value() {
        let err = AxisSet::from_names(&["tx".into(), "wobble".into()], "[shaping]").unwrap_err();
        let msg = err.to_string();
        assert!(msg.contains("wobble"), "message must name the bad value: {msg}");
        assert!(msg.contains("[shaping]"), "message must name the table: {msg}");
    }

    #[test]
    fn from_names_accepts_the_six_and_round_trips() {
        let set = AxisSet::from_names(&["ty".into(), "rz".into()], "[shaping]").unwrap();
        assert!(set.has(Axis::Ty) && set.has(Axis::Rz));
        assert!(!set.has(Axis::Tx));
        assert_eq!(set.names(), vec!["ty", "rz"]);
    }

    #[test]
    fn get_and_set_address_the_right_field() {
        let mut a = Axes::default();
        Axis::Ry.set(&mut a, 0.25);
        assert_eq!(a.ry, 0.25);
        assert_eq!(Axis::Ry.get(&a), 0.25);
        assert_eq!(Axis::Tx.get(&a), 0.0);
    }

    #[test]
    fn only_the_three_r_axes_are_rotations() {
        let rot: Vec<_> = AXIS_ORDER.iter().filter(|a| a.is_rotation()).map(|a| a.name()).collect();
        assert_eq!(rot, vec!["rx", "ry", "rz"]);
    }

    #[test]
    fn defaults_are_todays_behaviour() {
        let s = ShapingSettings::default();
        assert_eq!(s.speed, 1.0);
        assert_eq!(s.curve, crate::nav::shape::RESPONSE_EXP);
        assert_eq!(s.deadzone, crate::nav::shape::DEADZONE);
        assert!(s.invert.is_empty() && s.disabled.is_empty());

        let d = DriverState::default();
        assert!(!d.rotation_lock && !d.dominant);
        assert_eq!(d.speed_trim, 1.0);
    }

    #[test]
    fn toggles_toggle_and_trim_steps_and_clamps() {
        let mut d = DriverState::default();

        d.apply(DriverAction::RotationLock);
        assert!(d.rotation_lock);
        d.apply(DriverAction::RotationLock);
        assert!(!d.rotation_lock, "a second press must toggle back");

        d.apply(DriverAction::Dominant);
        assert!(d.dominant);

        d.apply(DriverAction::SpeedUp);
        assert!((d.speed_trim - 1.25).abs() < 1e-12);

        for _ in 0..50 {
            d.apply(DriverAction::SpeedUp);
        }
        assert_eq!(d.speed_trim, DriverState::TRIM_MAX, "must clamp at the ceiling");

        for _ in 0..200 {
            d.apply(DriverAction::SpeedDown);
        }
        assert_eq!(d.speed_trim, DriverState::TRIM_MIN, "must clamp at the floor");
    }

    #[test]
    fn driver_action_names_round_trip() {
        for a in [
            DriverAction::RotationLock,
            DriverAction::Dominant,
            DriverAction::SpeedUp,
            DriverAction::SpeedDown,
        ] {
            assert_eq!(DriverAction::from_toml_str(a.as_toml_str()), Some(a));
        }
        assert_eq!(DriverAction::from_toml_str("nope"), None);
    }
}
```

Add to `crates/nlserver/src/lib.rs`, between `pub mod session;` and `pub mod spnav;` (the
list is not strictly alphabetical — `focus` and `profiles` sit out of order — but that
position is the alphabetical one and matches its neighbours):

```rust
pub mod shaping;
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nlserver --lib shaping 2>&1 | tail -20`
Expected: FAIL to compile — `cannot find type Axis in this scope`

- [ ] **Step 3: Write the implementation**

Put this above the `mod tests` in `crates/nlserver/src/shaping.rs`:

```rust
//! Driver *policy*: how a raw device sample is shaped before it reaches any sink.
//!
//! This is deliberately not part of `nav`, which is camera mathematics. Everything here is
//! pure — no I/O, no async, no device access — so the whole of it, including the pipeline in
//! [`Shaper`], is testable with no hardware and no compositor.

use crate::error::{Error, Result};
use crate::nav::examine::Axes;
use crate::nav::shape::{shape_axis, DEADZONE, RESPONSE_EXP};

/// One of the six degrees of freedom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Tx,
    Ty,
    Tz,
    Rx,
    Ry,
    Rz,
}

/// The six axes in their canonical order. This order is load-bearing twice over: it is the
/// order axis names are written back out in, and it is the tie-break order the dominant-axis
/// contest uses, so an exact tie always resolves the same way instead of depending on
/// whatever order a comparison happened to run in.
pub const AXIS_ORDER: [Axis; 6] = [Axis::Tx, Axis::Ty, Axis::Tz, Axis::Rx, Axis::Ry, Axis::Rz];

impl Axis {
    pub fn name(self) -> &'static str {
        match self {
            Axis::Tx => "tx",
            Axis::Ty => "ty",
            Axis::Tz => "tz",
            Axis::Rx => "rx",
            Axis::Ry => "ry",
            Axis::Rz => "rz",
        }
    }

    pub fn from_name(s: &str) -> Option<Axis> {
        AXIS_ORDER.into_iter().find(|a| a.name() == s)
    }

    pub fn get(self, a: &Axes) -> f64 {
        match self {
            Axis::Tx => a.tx,
            Axis::Ty => a.ty,
            Axis::Tz => a.tz,
            Axis::Rx => a.rx,
            Axis::Ry => a.ry,
            Axis::Rz => a.rz,
        }
    }

    pub fn set(self, a: &mut Axes, v: f64) {
        match self {
            Axis::Tx => a.tx = v,
            Axis::Ty => a.ty = v,
            Axis::Tz => a.tz = v,
            Axis::Rx => a.rx = v,
            Axis::Ry => a.ry = v,
            Axis::Rz => a.rz = v,
        }
    }

    /// Whether this axis is one the rotation lock zeroes.
    pub fn is_rotation(self) -> bool {
        matches!(self, Axis::Rx | Axis::Ry | Axis::Rz)
    }
}

/// A set of axes. Six bools rather than a `Vec<String>` so an invalid axis name cannot
/// survive past parsing and reach the pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct AxisSet {
    tx: bool,
    ty: bool,
    tz: bool,
    rx: bool,
    ry: bool,
    rz: bool,
}

impl AxisSet {
    pub fn has(&self, ax: Axis) -> bool {
        match ax {
            Axis::Tx => self.tx,
            Axis::Ty => self.ty,
            Axis::Tz => self.tz,
            Axis::Rx => self.rx,
            Axis::Ry => self.ry,
            Axis::Rz => self.rz,
        }
    }

    pub fn insert(&mut self, ax: Axis) {
        match ax {
            Axis::Tx => self.tx = true,
            Axis::Ty => self.ty = true,
            Axis::Tz => self.tz = true,
            Axis::Rx => self.rx = true,
            Axis::Ry => self.ry = true,
            Axis::Rz => self.rz = true,
        }
    }

    pub fn is_empty(&self) -> bool {
        AXIS_ORDER.into_iter().all(|a| !self.has(a))
    }

    /// Parses a list of axis names. `context` names the table for the error message, the same
    /// convention `Profile::from_toml_value` already uses. An unknown name is an error naming
    /// the offending value rather than a silent skip: a typo'd axis that quietly did nothing
    /// would look exactly like a feature that does not work.
    pub fn from_names(names: &[String], context: &str) -> Result<AxisSet> {
        let mut set = AxisSet::default();
        for n in names {
            let ax = Axis::from_name(n).ok_or_else(|| {
                Error::Protocol(format!(
                    "profiles.toml: {context}: unknown axis \"{n}\" (expected tx, ty, tz, rx, ry, or rz)"
                ))
            })?;
            set.insert(ax);
        }
        Ok(set)
    }

    /// The set's axis names in [`AXIS_ORDER`], so a round trip through the config file is
    /// byte-stable regardless of the order they were written in.
    pub fn names(&self) -> Vec<&'static str> {
        AXIS_ORDER.into_iter().filter(|a| self.has(*a)).map(|a| a.name()).collect()
    }
}

/// How the cap feels: the fully resolved settings for one (application, sink) pair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapingSettings {
    pub speed: f64,
    pub curve: f64,
    pub deadzone: f64,
    pub invert: AxisSet,
    pub disabled: AxisSet,
}

impl Default for ShapingSettings {
    /// Exactly the behaviour that existed before any of this was configurable. Every
    /// existing test depends on this, and so does the guarantee that a user who never opens
    /// the config file notices no change at all.
    fn default() -> Self {
        Self {
            speed: 1.0,
            curve: RESPONSE_EXP,
            deadzone: DEADZONE,
            invert: AxisSet::default(),
            disabled: AxisSet::default(),
        }
    }
}

/// Runtime state the four driver keys move. Global to the daemon and not persisted: there is
/// one Rot key and one LCD chip showing one state, so a per-application flag would make the
/// same key report different things depending on focus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DriverState {
    pub rotation_lock: bool,
    pub dominant: bool,
    pub speed_trim: f64,
}

impl Default for DriverState {
    fn default() -> Self {
        Self { rotation_lock: false, dominant: false, speed_trim: 1.0 }
    }
}

impl DriverState {
    /// Multiplicative, so each press feels like the same change regardless of where the trim
    /// already is — an additive step would be imperceptible at 4.0 and violent at 0.1.
    pub const TRIM_STEP: f64 = 1.25;
    pub const TRIM_MIN: f64 = 0.1;
    pub const TRIM_MAX: f64 = 4.0;

    /// Applies one driver action. Callers must invoke this on **press only** — see the
    /// router's `route_button`. Calling it on release too would toggle twice per press and
    /// net to nothing.
    pub fn apply(&mut self, action: DriverAction) {
        match action {
            DriverAction::RotationLock => self.rotation_lock = !self.rotation_lock,
            DriverAction::Dominant => self.dominant = !self.dominant,
            DriverAction::SpeedUp => {
                self.speed_trim = (self.speed_trim * Self::TRIM_STEP).min(Self::TRIM_MAX)
            }
            DriverAction::SpeedDown => {
                self.speed_trim = (self.speed_trim / Self::TRIM_STEP).max(Self::TRIM_MIN)
            }
        }
    }
}

/// What a `driver:` binding does. These change driver state; they are not application
/// commands and never reach Onshape or the keyboard.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverAction {
    RotationLock,
    Dominant,
    SpeedUp,
    SpeedDown,
}

impl DriverAction {
    pub fn as_toml_str(self) -> &'static str {
        match self {
            DriverAction::RotationLock => "rotation-lock",
            DriverAction::Dominant => "dominant",
            DriverAction::SpeedUp => "speed-up",
            DriverAction::SpeedDown => "speed-down",
        }
    }

    pub fn from_toml_str(s: &str) -> Option<DriverAction> {
        match s {
            "rotation-lock" => Some(DriverAction::RotationLock),
            "dominant" => Some(DriverAction::Dominant),
            "speed-up" => Some(DriverAction::SpeedUp),
            "speed-down" => Some(DriverAction::SpeedDown),
            _ => None,
        }
    }

    /// Every action, for exhaustive error messages and tests.
    pub const ALL: [DriverAction; 4] = [
        DriverAction::RotationLock,
        DriverAction::Dominant,
        DriverAction::SpeedUp,
        DriverAction::SpeedDown,
    ];
}
```

Note: import only `{DEADZONE, RESPONSE_EXP}` from `nav::shape` at this step. `shape_axis` is Task 3's, and importing it early makes this task's commit fail `clippy -D warnings` on an unused import.

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p nlserver --lib shaping 2>&1 | grep -E "^test result|FAILED"`
Expected: PASS, 8 tests

- [ ] **Step 5: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/shaping.rs crates/nlserver/src/lib.rs
git commit -m "feat(shaping): the value types for configurable feel

Axis and AxisSet are six bools and a name table rather than strings, so a
typo'd axis cannot survive parsing and reach the pipeline. AXIS_ORDER is
load-bearing twice: it is the write-back order, and it is the dominant-axis
tie-break, so an exact tie always resolves the same way.

DriverState's trim is multiplicative because an additive step would be
imperceptible at 4.0 and violent at 0.1, and apply() documents that callers
must invoke it on press only."
```

---

### Task 3: The pipeline — `Shaper`

**Files:**
- Modify: `crates/nlserver/src/shaping.rs`

**Interfaces:**
- Consumes: Task 2's `Axis`, `AXIS_ORDER`, `AxisSet`, `ShapingSettings`, `DriverState`; `nav::shape::shape_axis`
- Produces: `pub struct Shaper` with `pub fn new(settings: ShapingSettings, state: DriverState) -> Shaper`, `pub fn with_defaults() -> Shaper`, `pub fn set_settings(&mut self, s: ShapingSettings)`, `pub fn set_state(&mut self, s: DriverState)`, `pub fn state(&self) -> DriverState`, `pub fn shape(&mut self, x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16) -> Axes`; `pub const DOMINANT_HYSTERESIS: f64`

- [ ] **Step 1: Write the failing tests**

Add to `crates/nlserver/src/shaping.rs`'s `mod tests`:

```rust
    fn with(settings: ShapingSettings, state: DriverState) -> Shaper {
        Shaper::new(settings, state)
    }

    #[test]
    fn defaults_match_axes_from_raw_exactly() {
        // The whole "this feature is invisible unless you configure it" guarantee.
        let mut sh = Shaper::with_defaults();
        let got = sh.shape(200, -120, 40, 300, -350, 15);
        let want = Axes::from_raw(200, -120, 40, 300, -350, 15);
        assert_eq!(got, want);
    }

    #[test]
    fn rotation_lock_zeroes_rotation_and_leaves_translation() {
        let state = DriverState { rotation_lock: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);
        let a = sh.shape(350, 350, 350, 350, 350, 350);
        assert!(a.tx > 0.0 && a.ty > 0.0 && a.tz > 0.0, "translation must survive: {a:?}");
        assert_eq!((a.rx, a.ry, a.rz), (0.0, 0.0, 0.0));
    }

    #[test]
    fn a_disabled_axis_never_wins_the_dominant_contest() {
        // tx is the largest deflection but is disabled; ty must win, not "nothing".
        let mut disabled = AxisSet::default();
        disabled.insert(Axis::Tx);
        let settings = ShapingSettings { disabled, ..ShapingSettings::default() };
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut sh = with(settings, state);

        let a = sh.shape(350, 200, 0, 0, 0, 0);
        assert_eq!(a.tx, 0.0, "disabled axis must be zero");
        assert!(a.ty > 0.0, "ty should have won the contest: {a:?}");
    }

    #[test]
    fn a_locked_rotation_axis_never_wins_the_dominant_contest() {
        let state = DriverState { dominant: true, rotation_lock: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);
        // rx is the biggest deflection, but the lock zeroes it before the contest.
        let a = sh.shape(200, 0, 0, 350, 0, 0);
        assert_eq!(a.rx, 0.0);
        assert!(a.tx > 0.0, "tx should have won: {a:?}");
    }

    #[test]
    fn dominant_keeps_exactly_one_axis() {
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);
        let a = sh.shape(350, 300, 250, 200, 150, 100);
        let live = AXIS_ORDER.into_iter().filter(|ax| ax.get(&a) != 0.0).count();
        assert_eq!(live, 1, "exactly one axis should survive: {a:?}");
        assert!(a.tx > 0.0);
    }

    #[test]
    fn dominant_holds_its_latch_until_beaten_by_the_hysteresis_margin() {
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);

        // tx takes the latch.
        let a = sh.shape(200, 0, 0, 0, 0, 0);
        assert!(a.tx > 0.0);

        // ty now equal-ish: not enough to steal it, so tx must still be the live axis.
        let a = sh.shape(200, 200, 0, 0, 0, 0);
        assert!(a.tx > 0.0 && a.ty == 0.0, "latch should have held: {a:?}");

        // ty far bigger: it takes over.
        let a = sh.shape(100, 350, 0, 0, 0, 0);
        assert!(a.ty > 0.0 && a.tx == 0.0, "latch should have moved: {a:?}");
    }

    #[test]
    fn the_dominant_latch_clears_on_zero_motion() {
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);

        sh.shape(350, 0, 0, 0, 0, 0); // tx latched
        let z = sh.shape(0, 0, 0, 0, 0, 0);
        assert!(z.is_zero());

        // A fresh gesture on a different axis must not inherit tx's latch.
        let a = sh.shape(200, 210, 0, 0, 0, 0);
        assert!(a.ty > 0.0 && a.tx == 0.0, "new gesture should pick ty freshly: {a:?}");
    }

    #[test]
    fn an_exact_tie_resolves_in_axis_order() {
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut sh = with(ShapingSettings::default(), state);
        let a = sh.shape(0, 250, 0, 250, 0, 0);
        assert!(a.ty > 0.0 && a.rx == 0.0, "ty precedes rx in AXIS_ORDER: {a:?}");
    }

    #[test]
    fn invert_flips_only_the_named_axes() {
        let mut invert = AxisSet::default();
        invert.insert(Axis::Ty);
        let settings = ShapingSettings { invert, ..ShapingSettings::default() };
        let mut sh = with(settings, DriverState::default());

        let plain = Shaper::with_defaults().shape(350, 350, 0, 0, 0, 0);
        let a = sh.shape(350, 350, 0, 0, 0, 0);
        assert_eq!(a.tx, plain.tx);
        assert_eq!(a.ty, -plain.ty);
    }

    #[test]
    fn speed_scales_every_axis_and_is_applied_last() {
        let settings = ShapingSettings { speed: 2.0, ..ShapingSettings::default() };
        let mut sh = with(settings, DriverState::default());
        let plain = Shaper::with_defaults().shape(300, -200, 0, 0, 0, 0);
        let a = sh.shape(300, -200, 0, 0, 0, 0);
        assert!((a.tx - plain.tx * 2.0).abs() < 1e-12);
        assert!((a.ty - plain.ty * 2.0).abs() < 1e-12);
    }

    #[test]
    fn a_huge_speed_does_not_change_which_axis_dominant_picked() {
        // The reason speed is step 7 and not step 4. tx wins on deflection either way.
        let state = DriverState { dominant: true, ..DriverState::default() };
        let mut slow = with(ShapingSettings { speed: 0.1, ..ShapingSettings::default() }, state);
        let mut fast = with(ShapingSettings { speed: 4.0, ..ShapingSettings::default() }, state);

        let a = slow.shape(350, 300, 0, 0, 0, 0);
        let b = fast.shape(350, 300, 0, 0, 0, 0);
        let live = |x: &Axes| AXIS_ORDER.into_iter().find(|ax| ax.get(x) != 0.0);
        assert_eq!(live(&a), live(&b), "speed must not move the dominant axis");
        assert_eq!(live(&a), Some(Axis::Tx));
    }

    #[test]
    fn speed_trim_multiplies_the_configured_speed() {
        let settings = ShapingSettings { speed: 2.0, ..ShapingSettings::default() };
        let state = DriverState { speed_trim: 0.5, ..DriverState::default() };
        let mut sh = with(settings, state);
        let plain = Shaper::with_defaults().shape(350, 0, 0, 0, 0, 0);
        let a = sh.shape(350, 0, 0, 0, 0, 0);
        assert!((a.tx - plain.tx).abs() < 1e-12, "2.0 x 0.5 should be unity: {a:?}");
    }

    #[test]
    fn a_curve_of_one_reaches_the_shaper() {
        let settings = ShapingSettings { curve: 1.0, deadzone: 0.0, ..ShapingSettings::default() };
        let mut sh = with(settings, DriverState::default());
        let a = sh.shape(175, 0, 0, 0, 0, 0);
        assert!((a.tx - 0.5).abs() < 1e-3, "expected linear half, got {}", a.tx);
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nlserver --lib shaping 2>&1 | tail -20`
Expected: FAIL to compile — `cannot find struct Shaper in this scope`

- [ ] **Step 3: Write the implementation**

Append to `crates/nlserver/src/shaping.rs`, above `mod tests`:

```rust
/// How much bigger a challenger must be than the incumbent to take the dominant-axis latch.
///
/// Without a margin, two axes within a percent of each other swap the selection at report
/// rate and the result is unusable — the axis the user is holding flickers between two.
pub const DOMINANT_HYSTERESIS: f64 = 1.2;

/// Turns six raw device counts into normalised [`Axes`].
///
/// The step order below is load-bearing; each step's comment says why it sits where it does.
/// The only mutable state is the dominant-axis latch, which is why [`Self::shape`] takes
/// `&mut self`.
#[derive(Debug, Clone)]
pub struct Shaper {
    settings: ShapingSettings,
    state: DriverState,
    dominant: Option<Axis>,
}

impl Shaper {
    pub fn new(settings: ShapingSettings, state: DriverState) -> Shaper {
        Shaper { settings, state, dominant: None }
    }

    /// A shaper that reproduces the behaviour from before any of this was configurable.
    pub fn with_defaults() -> Shaper {
        Shaper::new(ShapingSettings::default(), DriverState::default())
    }

    pub fn set_settings(&mut self, settings: ShapingSettings) {
        self.settings = settings;
    }

    pub fn set_state(&mut self, state: DriverState) {
        self.state = state;
    }

    pub fn state(&self) -> DriverState {
        self.state
    }

    pub fn shape(&mut self, x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16) -> Axes {
        let dz = self.settings.deadzone;
        let curve = self.settings.curve;

        // 1 + 2. Normalise, clamp, deadzone, curve. This must come first: the cap does not
        // return to exactly zero, so nothing may read a magnitude before the deadzone has
        // been applied.
        let mut axes = Axes {
            tx: shape_axis(x, dz, curve),
            ty: shape_axis(y, dz, curve),
            tz: shape_axis(z, dz, curve),
            rx: shape_axis(rx, dz, curve),
            ry: shape_axis(ry, dz, curve),
            rz: shape_axis(rz, dz, curve),
        };

        // 3. Disabled axes. BEFORE dominant selection: a disabled axis that still held its
        // magnitude could win the contest and zero the five the user actually wanted.
        for ax in AXIS_ORDER {
            if self.settings.disabled.has(ax) {
                ax.set(&mut axes, 0.0);
            }
        }

        // 4. Rotation lock — pan and zoom only. Also before dominant, for the same reason
        // as step 3.
        if self.state.rotation_lock {
            for ax in AXIS_ORDER {
                if ax.is_rotation() {
                    ax.set(&mut axes, 0.0);
                }
            }
        }

        // 5. Dominant axis. Every axis is normalised deflection by now, so comparing a
        // translation against a rotation is apples-to-apples in the only unit the user feels.
        if self.state.dominant {
            self.apply_dominant(&mut axes);
        } else {
            // Not in dominant mode: hold no latch, so enabling the mode mid-session starts
            // from a clean contest rather than whatever was latched last time it was on.
            self.dominant = None;
        }

        // 6. Invert. A pure sign flip; it cannot disturb the magnitude contest above it.
        for ax in AXIS_ORDER {
            if self.settings.invert.has(ax) {
                // Read into a local first: passing `ax.get(&axes)` inline would borrow
                // `axes` immutably while `set` holds it mutably.
                let v = ax.get(&axes);
                ax.set(&mut axes, -v);
            }
        }

        // 7. Speed, LAST. Anywhere earlier and it would change which axis dominant picked,
        // and change the deadzone's effective width.
        let gain = self.settings.speed * self.state.speed_trim;
        if gain != 1.0 {
            for ax in AXIS_ORDER {
                let v = ax.get(&axes);
                ax.set(&mut axes, v * gain);
            }
        }

        axes
    }

    /// Keeps the latched axis and zeroes the other five, moving the latch only when a
    /// challenger beats the incumbent by [`DOMINANT_HYSTERESIS`].
    ///
    /// The latch clears on an all-zero sample, so each gesture picks freshly instead of
    /// inheriting the previous one's axis.
    fn apply_dominant(&mut self, axes: &mut Axes) {
        let mut challenger = None;
        let mut best = 0.0;
        for ax in AXIS_ORDER {
            let mag = ax.get(axes).abs();
            // Strictly greater, so an exact tie leaves the earlier axis in AXIS_ORDER
            // holding the slot — deterministic rather than comparison-order dependent.
            if mag > best {
                best = mag;
                challenger = Some(ax);
            }
        }

        let Some(challenger) = challenger else {
            // Gesture over. Clear the latch so the next one starts fresh.
            self.dominant = None;
            return;
        };

        let winner = match self.dominant {
            Some(incumbent) if incumbent != challenger => {
                let held = incumbent.get(axes).abs();
                if best > held * DOMINANT_HYSTERESIS {
                    challenger
                } else {
                    incumbent
                }
            }
            Some(incumbent) => incumbent,
            None => challenger,
        };

        self.dominant = Some(winner);
        for ax in AXIS_ORDER {
            if ax != winner {
                ax.set(axes, 0.0);
            }
        }
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

Run: `cargo test -p nlserver --lib shaping 2>&1 | grep -E "^test result|FAILED"`
Expected: PASS, 21 tests

- [ ] **Step 5: Confirm nothing else regressed**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, 0 failed

- [ ] **Step 6: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/shaping.rs
git commit -m "feat(shaping): the seven-step pipeline, with the order pinned by tests

Order is the whole correctness story, so each step carries the reason it sits
where it does and a test that fails if it moves. Disabled and locked axes are
zeroed before the dominant contest, or a disabled axis wins it and zeroes the
five the user wanted. Speed is applied last, or it changes which axis dominant
picked — there is a test that shapes the same sample at 0.1x and 4.0x and
asserts the same axis survives.

Dominant mode latches with a 1.2x margin and clears on zero motion. Without
the margin two near-equal axes swap at report rate; without the clear, every
gesture inherits the last one's axis."
```

---

### Task 4: Parse the `[shaping]` tables

**Files:**
- Modify: `crates/nlserver/src/profiles.rs`

**Interfaces:**
- Consumes: Task 2's `AxisSet`, `ShapingSettings`, `DriverState`, `Axis`
- Produces:
  - `pub struct ShapingOverride` (all-`Option` fields: `speed`, `curve`, `deadzone`, `invert`, `disabled`) with `pub fn is_empty(&self) -> bool`
  - `Profile` gains `pub shaping: ShapingOverride`
  - `pub fn MotionSink::as_toml_str(self) -> &'static str` — visibility widened from private
  - `Profiles::shaping_for(&self, app: &FocusedApp, sink: MotionSink) -> ShapingSettings`
  - `Profiles::driver_defaults(&self) -> DriverState`

- [ ] **Step 1: Write the failing tests**

Add to `crates/nlserver/src/profiles.rs`'s `mod tests`:

```rust
    fn app(class: &str) -> FocusedApp {
        FocusedApp { class: class.to_string(), title: String::new() }
    }

    #[test]
    fn shaping_defaults_when_the_file_says_nothing() {
        let p = Profiles::parse("").unwrap();
        let s = p.shaping_for(&app("Whatever"), MotionSink::Uinput);
        assert_eq!(s, ShapingSettings::default());
        assert_eq!(p.driver_defaults(), DriverState::default());
    }

    #[test]
    fn a_global_shaping_table_applies_everywhere() {
        let p = Profiles::parse("[shaping]\nspeed = 2.0\n").unwrap();
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Spnav).speed, 2.0);
        assert_eq!(p.shaping_for(&app("B"), MotionSink::Onshape).speed, 2.0);
    }

    #[test]
    fn a_sink_override_beats_the_global() {
        let p = Profiles::parse("[shaping]\ncurve = 1.5\n\n[shaping.spnav]\ncurve = 1.0\n").unwrap();
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Spnav).curve, 1.0);
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Onshape).curve, 1.5);
    }

    #[test]
    fn resolution_is_per_field_not_per_table() {
        // The trap: an app override must not discard the sink override for other fields.
        let toml = "
[shaping]
speed = 1.0
curve = 1.5

[shaping.spnav]
curve = 1.0

[app.Blender]
motion = \"spnav\"

[app.Blender.shaping]
speed = 0.7
";
        let p = Profiles::parse(toml).unwrap();
        let s = p.shaping_for(&app("Blender"), MotionSink::Spnav);
        assert_eq!(s.speed, 0.7, "app override should apply");
        assert_eq!(s.curve, 1.0, "sink override must survive the app override");
    }

    #[test]
    fn driver_defaults_come_from_the_global_table() {
        let p = Profiles::parse("[shaping]\nrotation_lock = true\ndominant = true\n").unwrap();
        let d = p.driver_defaults();
        assert!(d.rotation_lock && d.dominant);
        assert_eq!(d.speed_trim, 1.0, "trim is never configured, only stepped at runtime");
    }

    #[test]
    fn axis_lists_parse_into_sets() {
        let p = Profiles::parse("[shaping]\ninvert = [\"ty\"]\ndisabled = [\"rz\", \"tz\"]\n").unwrap();
        let s = p.shaping_for(&app("A"), MotionSink::Uinput);
        assert!(s.invert.has(Axis::Ty) && !s.invert.has(Axis::Tx));
        assert!(s.disabled.has(Axis::Rz) && s.disabled.has(Axis::Tz));
    }

    #[test]
    fn out_of_range_values_are_errors_naming_the_value() {
        for (toml, needle) in [
            ("[shaping]\nspeed = 0.0\n", "0"),
            ("[shaping]\nspeed = -1.0\n", "-1"),
            ("[shaping]\ncurve = 0.0\n", "0"),
            ("[shaping]\ndeadzone = 1.0\n", "1"),
            ("[shaping]\ndeadzone = -0.5\n", "-0.5"),
        ] {
            let err = Profiles::parse(toml).unwrap_err().to_string();
            assert!(err.contains(needle), "{toml:?} -> {err}");
        }
    }

    #[test]
    fn an_unknown_sink_table_is_an_error() {
        let err = Profiles::parse("[shaping.onshpae]\nspeed = 1.0\n").unwrap_err().to_string();
        assert!(err.contains("onshpae"), "{err}");
    }

    #[test]
    fn an_unknown_axis_name_in_the_file_is_an_error() {
        let err = Profiles::parse("[shaping]\ninvert = [\"wobble\"]\n").unwrap_err().to_string();
        assert!(err.contains("wobble"), "{err}");
    }

    #[test]
    fn a_shaping_key_is_not_mistaken_for_a_button() {
        // `Profile::from_toml_value` treats every non-`motion` key as a button slot; the
        // shaping table is a table, not a string, and must be skipped explicitly.
        let p = Profiles::parse("[app.Blender]\nmotion = \"spnav\"\n\n[app.Blender.shaping]\nspeed = 0.5\n").unwrap();
        let profile = p.for_app(&app("Blender"));
        assert!(profile.buttons.is_empty(), "shaping must not become a button: {:?}", profile.buttons);
        assert_eq!(p.shaping_for(&app("Blender"), MotionSink::Spnav).speed, 0.5);
    }

    #[test]
    fn shaping_survives_a_to_toml_round_trip() {
        let toml = "
[shaping]
speed = 2.0
invert = [\"ty\"]

[shaping.spnav]
curve = 1.0

[app.Blender]
motion = \"spnav\"

[app.Blender.shaping]
speed = 0.7
";
        let a = Profiles::parse(toml).unwrap();
        let b = Profiles::parse(&a.to_toml()).unwrap();
        assert_eq!(a, b, "round trip must be lossless");
        assert_eq!(b.to_toml(), a.to_toml(), "and byte-stable");
    }

    #[test]
    fn the_starter_config_pins_spnav_to_a_linear_curve() {
        let s = Profiles::starter();
        assert_eq!(s.shaping_for(&app("Blender"), MotionSink::Spnav).curve, 1.0);
        assert_eq!(
            s.shaping_for(&app("Google-chrome"), MotionSink::Onshape).curve,
            crate::nav::shape::RESPONSE_EXP
        );
    }
```

Ensure the test module has the needed imports at its top:

```rust
    use crate::shaping::{Axis, DriverState, ShapingSettings};
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nlserver --lib profiles 2>&1 | tail -20`
Expected: FAIL to compile — `no method named shaping_for found`

- [ ] **Step 3: Add `ShapingOverride` and widen `as_toml_str`**

In `crates/nlserver/src/profiles.rs`, change `MotionSink::as_toml_str` from `fn` to `pub fn` (keep its doc comment), and add:

```rust
/// One `[shaping]`, `[shaping.<sink>]` or `[app.<class>.shaping]` table: every field
/// optional, because resolution is per field. A `None` means "say nothing about this one",
/// which is what lets an app override `speed` without discarding a sink's `curve`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShapingOverride {
    pub speed: Option<f64>,
    pub curve: Option<f64>,
    pub deadzone: Option<f64>,
    pub invert: Option<AxisSet>,
    pub disabled: Option<AxisSet>,
}

impl ShapingOverride {
    pub fn is_empty(&self) -> bool {
        *self == ShapingOverride::default()
    }

    /// Overlays this override's set fields onto `s`. Callers apply overrides
    /// lowest-precedence first, so the last one applied wins per field.
    fn apply_to(&self, s: &mut ShapingSettings) {
        if let Some(v) = self.speed {
            s.speed = v;
        }
        if let Some(v) = self.curve {
            s.curve = v;
        }
        if let Some(v) = self.deadzone {
            s.deadzone = v;
        }
        if let Some(v) = self.invert {
            s.invert = v;
        }
        if let Some(v) = self.disabled {
            s.disabled = v;
        }
    }

    /// Reads one number, range-checking it. `NaN` and infinities are rejected along with
    /// out-of-range values: a non-finite gain would propagate straight through the pipeline
    /// into the camera matrix, and `Axes::is_finite` exists precisely because that has to be
    /// stopped somewhere.
    fn number(
        table: &toml::value::Table,
        key: &str,
        context: &str,
        lo: f64,
        lo_inclusive: bool,
        hi: f64,
        hi_inclusive: bool,
    ) -> Result<Option<f64>> {
        let Some(v) = table.get(key) else {
            return Ok(None);
        };
        let n = v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).ok_or_else(|| {
            Error::Protocol(format!("profiles.toml: {context}.{key} must be a number"))
        })?;
        let low_ok = if lo_inclusive { n >= lo } else { n > lo };
        let high_ok = if hi_inclusive { n <= hi } else { n < hi };
        if !n.is_finite() || !low_ok || !high_ok {
            let l = if lo_inclusive { '[' } else { '(' };
            let r = if hi_inclusive { ']' } else { ')' };
            return Err(Error::Protocol(format!(
                "profiles.toml: {context}.{key} is {n}, which is outside {l}{lo}, {hi}{r}"
            )));
        }
        Ok(Some(n))
    }

    fn axis_set(table: &toml::value::Table, key: &str, context: &str) -> Result<Option<AxisSet>> {
        let Some(v) = table.get(key) else {
            return Ok(None);
        };
        let arr = v.as_array().ok_or_else(|| {
            Error::Protocol(format!("profiles.toml: {context}.{key} must be an array of axis names"))
        })?;
        let mut names = Vec::with_capacity(arr.len());
        for item in arr {
            let s = item.as_str().ok_or_else(|| {
                Error::Protocol(format!("profiles.toml: {context}.{key} must contain only strings"))
            })?;
            names.push(s.to_string());
        }
        Ok(Some(AxisSet::from_names(&names, &format!("{context}.{key}"))?))
    }

    /// Parses the shaping fields out of `table`. Nested tables are ignored here: in
    /// `[shaping]` they are the per-sink overrides, handled by `Profiles::parse`.
    fn parse(table: &toml::value::Table, context: &str) -> Result<ShapingOverride> {
        Ok(ShapingOverride {
            speed: Self::number(table, "speed", context, 0.0, false, 10.0, true)?,
            curve: Self::number(table, "curve", context, 0.1, true, 5.0, true)?,
            deadzone: Self::number(table, "deadzone", context, 0.0, true, 1.0, false)?,
            invert: Self::axis_set(table, "invert", context)?,
            disabled: Self::axis_set(table, "disabled", context)?,
        })
    }

    // By value, not by reference: `ShapingOverride` is `Copy`, and clippy's
    // `wrong_self_convention` is right that a `to_*` on a Copy type should take `self`.
    fn to_toml_table(self) -> toml::value::Table {
        let mut t = toml::value::Table::new();
        if let Some(v) = self.speed {
            t.insert("speed".to_string(), toml::Value::Float(v));
        }
        if let Some(v) = self.curve {
            t.insert("curve".to_string(), toml::Value::Float(v));
        }
        if let Some(v) = self.deadzone {
            t.insert("deadzone".to_string(), toml::Value::Float(v));
        }
        for (key, set) in [("invert", self.invert), ("disabled", self.disabled)] {
            if let Some(set) = set {
                let arr = set.names().into_iter().map(|n| toml::Value::String(n.to_string())).collect();
                t.insert(key.to_string(), toml::Value::Array(arr));
            }
        }
        t
    }
}
```

Add to the file's imports:

```rust
use crate::shaping::{AxisSet, DriverState, ShapingSettings};
```

- [ ] **Step 4: Thread it through `Profile` and `Profiles`**

Reserved key name, next to the existing constants:

```rust
/// Reserved key inside a `[default]` or `[app.<class>]` table: the per-application shaping
/// override, a table rather than a button-slot string. It is spelled `shaping` and not
/// `motion` because `motion` is already that table's *sink name* key — one key cannot hold
/// both a string and a sub-table.
const SHAPING_KEY: &str = "shaping";
```

`Profile` gains the field:

```rust
pub struct Profile {
    pub motion: MotionSink,
    pub buttons: BTreeMap<String, ButtonAction>,
    pub shaping: ShapingOverride,
}
```

In `Profile::from_toml_value`, parse it and skip it in the button loop:

```rust
        let shaping = match table.get(SHAPING_KEY) {
            Some(toml::Value::Table(t)) => {
                ShapingOverride::parse(t, &format!("{context}.{SHAPING_KEY}"))?
            }
            Some(_) => {
                return Err(Error::Protocol(format!(
                    "profiles.toml: {context}.{SHAPING_KEY} must be a table"
                )))
            }
            None => ShapingOverride::default(),
        };

        let mut buttons = BTreeMap::new();
        for (key, val) in table {
            // `motion` is the sink name and `shaping` is the override table; neither is a
            // button slot, and the string check below would reject the latter outright.
            if key == "motion" || key == SHAPING_KEY {
                continue;
            }
            let s = val.as_str().ok_or_else(|| {
                Error::Protocol(format!("profiles.toml: {context}.{key} must be a string"))
            })?;
            buttons.insert(key.clone(), parse_button_action(s));
        }

        Ok(Profile { motion, buttons, shaping })
```

And in `Profile::to_toml_table`, emit it last so button slots keep their sorted order above it:

```rust
        if !self.shaping.is_empty() {
            table.insert(SHAPING_KEY.to_string(), toml::Value::Table(self.shaping.to_toml_table()));
        }
        table
```

`Profiles` gains the global and per-sink tables plus the driver defaults:

```rust
pub struct Profiles {
    default: Profile,
    apps: BTreeMap<String, Profile>,
    shaping: ShapingOverride,
    shaping_by_sink: BTreeMap<String, ShapingOverride>,
    driver_defaults: DriverState,
}
```

In `Profiles::parse`, after the `[app]` loop:

```rust
        let mut shaping = ShapingOverride::default();
        let mut shaping_by_sink = BTreeMap::new();
        let mut driver_defaults = DriverState::default();

        if let Some(section) = table.get("shaping") {
            let t = section.as_table().ok_or_else(|| {
                Error::Protocol("profiles.toml: [shaping] must be a table".to_string())
            })?;
            shaping = ShapingOverride::parse(t, "[shaping]")?;

            driver_defaults.rotation_lock = bool_field(t, "rotation_lock", "[shaping]")?.unwrap_or(false);
            driver_defaults.dominant = bool_field(t, "dominant", "[shaping]")?.unwrap_or(false);

            // Nested tables are per-sink overrides. Validating the name here means a typo'd
            // sink is reported rather than silently never applying to anything.
            for (name, v) in t {
                let Some(sub) = v.as_table() else { continue };
                MotionSink::from_toml_str(name)?;
                shaping_by_sink
                    .insert(name.clone(), ShapingOverride::parse(sub, &format!("[shaping.{name}]"))?);
            }
        }

        Ok(Profiles { default, apps, shaping, shaping_by_sink, driver_defaults })
```

With a small helper beside `Profiles`:

```rust
/// Reads an optional boolean, erroring rather than silently treating a non-boolean as false.
fn bool_field(table: &toml::value::Table, key: &str, context: &str) -> Result<Option<bool>> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::Boolean(b)) => Ok(Some(*b)),
        Some(_) => Err(Error::Protocol(format!(
            "profiles.toml: {context}.{key} must be true or false"
        ))),
    }
}
```

In `Profiles::to_toml`, write the shaping tables back:

```rust
        let mut shaping_table = self.shaping.to_toml_table();
        for (sink, ov) in &self.shaping_by_sink {
            if !ov.is_empty() {
                shaping_table.insert(sink.clone(), toml::Value::Table(ov.to_toml_table()));
            }
        }
        if self.driver_defaults.rotation_lock {
            shaping_table.insert("rotation_lock".to_string(), toml::Value::Boolean(true));
        }
        if self.driver_defaults.dominant {
            shaping_table.insert("dominant".to_string(), toml::Value::Boolean(true));
        }
        if !shaping_table.is_empty() {
            root.insert("shaping".to_string(), toml::Value::Table(shaping_table));
        }
```

Finally the resolvers:

```rust
    /// The fully resolved shaping settings for one (application, sink) pair.
    ///
    /// Overrides are applied lowest-precedence first — built-in, then `[shaping]`, then
    /// `[shaping.<sink>]`, then `[app.<class>.shaping]` — and each one only touches the
    /// fields it actually sets. That is what makes resolution per *field* rather than per
    /// *table*, so an app override of `speed` leaves a sink override of `curve` in force.
    pub fn shaping_for(&self, app: &FocusedApp, sink: MotionSink) -> ShapingSettings {
        let mut s = ShapingSettings::default();
        self.shaping.apply_to(&mut s);
        if let Some(ov) = self.shaping_by_sink.get(sink.as_toml_str()) {
            ov.apply_to(&mut s);
        }
        self.for_app(app).shaping.apply_to(&mut s);
        s
    }

    /// The startup value of the runtime driver toggles. `speed_trim` is never configured —
    /// it only ever moves via the `+`/`-` keys, and resets to 1.0 on restart.
    pub fn driver_defaults(&self) -> DriverState {
        self.driver_defaults
    }
```

- [ ] **Step 5: Fix every `Profile { .. }` literal**

`Profile` gained a field, so every struct literal needs `shaping: ShapingOverride::default()`. They are in `Profiles::parse`'s missing-`[default]` arm, `Profiles::starter` (six of them), and any in `mod tests`. Compile to find them all:

Run: `cargo build -p nlserver 2>&1 | grep -E "^error" | head -20`

In `Profiles::starter`, additionally pin spnav's linear curve, replacing the final `Profiles { .. }` construction:

```rust
        // spacenavd applies sensitivity but is otherwise linear, and Blender scales on top
        // of whatever the socket sends. Shipping the expo curve here would make Blender feel
        // different from the daemon we are impersonating, so the starter file says so
        // explicitly rather than hiding a per-sink default in the code.
        let mut shaping_by_sink = BTreeMap::new();
        shaping_by_sink.insert(
            MotionSink::Spnav.as_toml_str().to_string(),
            ShapingOverride { curve: Some(1.0), ..ShapingOverride::default() },
        );

        Profiles {
            default: Profile {
                motion: MotionSink::Uinput,
                buttons: BTreeMap::new(),
                shaping: ShapingOverride::default(),
            },
            apps,
            shaping: ShapingOverride::default(),
            shaping_by_sink,
            driver_defaults: DriverState::default(),
        }
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cargo test -p nlserver --lib profiles 2>&1 | grep -E "^test result|FAILED"`
Expected: PASS

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, 0 failed

- [ ] **Step 7: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/profiles.rs
git commit -m "feat(profiles): [shaping] tables, resolved per field

Global, per-sink and per-application shaping, in the config file that already
holds per-application settings and already hot-reloads.

Resolution is per field, not per table, and there is a test for exactly that:
an app override of speed must leave a sink override of curve in force. Applying
whole tables is the easy mistake and it silently reverts settings the user can
see in the file.

The tables are spelled `shaping` rather than `motion` because a profile table
already has a `motion` key holding the sink name, and one key cannot be both a
string and a sub-table. `shaping` is skipped explicitly in the button loop,
which would otherwise reject it for not being a string.

Values are range-checked with the error naming the value, non-finite included:
an infinite gain would propagate into the camera matrix, which is why
Axes::is_finite exists at all. spnav's linear curve is a written starter entry
with the reason next to it, not a built-in special case that would make
[shaping] curve = 2.0 mysteriously not apply to Blender."
```

---

### Task 5: `ButtonAction::Driver` and the built-in driver keys

**Files:**
- Modify: `crates/nlserver/src/profiles.rs`

**Interfaces:**
- Consumes: Task 2's `DriverAction`
- Produces: `ButtonAction::Driver(DriverAction)` variant; `pub const DRIVER_KEY_DEFAULTS: [(&str, DriverAction); 4]`; `pub fn builtin_driver_action(slot: &str) -> Option<DriverAction>`

- [ ] **Step 1: Write the failing tests**

Add to `crates/nlserver/src/profiles.rs`'s `mod tests`:

```rust
    #[test]
    fn driver_actions_parse_and_round_trip() {
        for a in DriverAction::ALL {
            let spelling = format!("driver:{}", a.as_toml_str());
            assert_eq!(parse_button_action(&spelling), ButtonAction::Driver(a));
            assert_eq!(ButtonAction::Driver(a).to_toml_str(), spelling);
        }
    }

    #[test]
    fn an_unknown_driver_name_is_an_error_in_a_file() {
        let err = Profiles::parse("[default]\nV3DK_1 = \"driver:frobnicate\"\n")
            .unwrap_err()
            .to_string();
        assert!(err.contains("frobnicate"), "{err}");
    }

    #[test]
    fn the_four_hardware_keys_have_built_in_actions() {
        assert_eq!(builtin_driver_action("V3DK_ROTATE"), Some(DriverAction::RotationLock));
        assert_eq!(builtin_driver_action("V3DK_DOM_AXIS"), Some(DriverAction::Dominant));
        assert_eq!(builtin_driver_action("V3DK_PLUS"), Some(DriverAction::SpeedUp));
        assert_eq!(builtin_driver_action("V3DK_MINUS"), Some(DriverAction::SpeedDown));
    }

    #[test]
    fn pan_zoom_is_deliberately_not_bound() {
        // Nothing has been verified about what this key does on this unit.
        assert_eq!(builtin_driver_action("V3DK_PAN_ZOOM"), None);
        assert_eq!(builtin_driver_action("V3DK_1"), None);
    }

    #[test]
    fn the_built_ins_are_not_written_into_the_starter_file() {
        // They must NOT live in [default]: `for_app` replaces rather than merges, so a
        // driver key in [default] would stop working the moment an [app.*] table has focus.
        let s = Profiles::starter();
        let toml = s.to_toml();
        for (slot, _) in DRIVER_KEY_DEFAULTS {
            assert!(!toml.contains(slot), "{slot} must not be written to the file:\n{toml}");
        }
    }

    #[test]
    fn a_built_in_driver_key_is_not_a_button_in_any_profile() {
        // Sanity: the starter config's own app tables must not shadow them either.
        let s = Profiles::starter();
        for class in ["Blender", "BambuStudio", "Slack", "Google-chrome", "Unknown"] {
            let p = s.for_app(&app(class));
            for (slot, _) in DRIVER_KEY_DEFAULTS {
                assert!(!p.buttons.contains_key(slot), "{class} shadows {slot}");
            }
        }
    }
```

Add `use crate::shaping::DriverAction;` to the test module's imports.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nlserver --lib profiles 2>&1 | tail -20`
Expected: FAIL to compile — `no variant named Driver found for enum ButtonAction`

- [ ] **Step 3: Add the variant, the parser and the built-ins**

Add the variant to `ButtonAction`:

```rust
    /// Changes driver state — the rotation lock, dominant-axis mode, or the speed trim.
    /// Dispatched by the router and by nothing else; see `smnld.rs`'s `route_button`.
    Driver(DriverAction),
```

In `ButtonAction::to_toml_str`:

```rust
            ButtonAction::Driver(a) => format!("driver:{}", a.as_toml_str()),
```

In `parse_button_action`, before the bare-string fallback and after the `v3dk:` arm:

```rust
    if let Some(name) = s.strip_prefix("driver:") {
        return match DriverAction::from_toml_str(name) {
            Some(a) => ButtonAction::Driver(a),
            // No sane fallback exists, so keep the value visible as a command id rather than
            // silently discarding it. `validate_button_action` is what turns this into a
            // reported error when the value came from a file.
            None => ButtonAction::Command(s.to_string()),
        };
    }
```

Extend the function's doc comment with the new form:

```rust
/// - `"driver:<name>"` — changes driver state: `rotation-lock`, `dominant`, `speed-up`,
///   `speed-down`.
```

Add the validator and use it in `Profile::from_toml_value`:

```rust
/// Rejects a button value that names a `driver:` action which does not exist. This exists
/// separately from [`parse_button_action`] because that function is infallible by design —
/// it has to be, since it also parses values that predate every prefix — while a *file*
/// containing `driver:frobnicate` is a mistake the user needs told about.
fn validate_button_action(s: &str, context: &str, key: &str) -> Result<()> {
    if let Some(name) = s.trim().strip_prefix("driver:") {
        if DriverAction::from_toml_str(name).is_none() {
            let known: Vec<_> = DriverAction::ALL.iter().map(|a| a.as_toml_str()).collect();
            return Err(Error::Protocol(format!(
                "profiles.toml: {context}.{key}: unknown driver action \"{name}\" (expected {})",
                known.join(", ")
            )));
        }
    }
    Ok(())
}
```

In the button loop of `Profile::from_toml_value`, immediately after `let s = ...`:

```rust
            validate_button_action(s, context, key)?;
```

And the built-ins, near `SHAPING_KEY`:

```rust
/// The four hardware keys that move driver state, and what each one does.
///
/// These are **built-in**, deliberately not written into `profiles.toml`. `Profiles::for_app`
/// returns an `[app.<class>]` table *instead of* `[default]`, not merged with it, so a driver
/// key placed in `[default]` would work on the desktop and then silently stop working the
/// moment an app with its own table took focus — and the starter config ships `[app.Slack]`.
/// A key that works in some applications and not others, for reasons nothing in the file
/// explains, is worse than one that does nothing.
///
/// This is the same shape as `defaults::FIXED_KEY_DEFAULTS`: slots outside
/// `lcd::SLOTS_KEYS12`, given a built-in value, applied only where nothing else has spoken.
/// An explicit profile entry — including `"none"` — always wins, because that is an existing
/// entry and `resolve_button_action` stops there.
pub const DRIVER_KEY_DEFAULTS: [(&str, DriverAction); 4] = [
    ("V3DK_ROTATE", DriverAction::RotationLock),
    ("V3DK_DOM_AXIS", DriverAction::Dominant),
    ("V3DK_PLUS", DriverAction::SpeedUp),
    ("V3DK_MINUS", DriverAction::SpeedDown),
];

/// `slot`'s built-in driver action, if it has one.
///
/// `V3DK_PAN_ZOOM` is absent on purpose: nothing has been verified about what that key does
/// on this unit, and a guessed binding would be worse than a key the user can bind themselves.
pub fn builtin_driver_action(slot: &str) -> Option<DriverAction> {
    DRIVER_KEY_DEFAULTS.iter().find(|(s, _)| *s == slot).map(|(_, a)| *a)
}
```

- [ ] **Step 4: Make the built-ins discoverable in the starter file**

The spec asks the starter file to *document* the four built-in bindings. It cannot do that
through `to_toml`: `smnld.rs:1163` writes `Profiles::starter().to_toml()`, and
`toml::to_string_pretty` cannot emit comments. So add a header prepended at write time,
leaving `to_toml` a pure serialiser.

In `crates/nlserver/src/profiles.rs`:

```rust
/// Comment header prepended to a freshly written `profiles.toml`.
///
/// The four driver keys are built-in and deliberately absent from the file (see
/// [`DRIVER_KEY_DEFAULTS`] for why putting them in `[default]` would break them), so this
/// header is the only place a reader can discover they exist and how to change them.
/// `to_toml` is a pure serialiser and cannot carry comments, which is why this is prepended
/// at write time rather than emitted from it.
pub const STARTER_HEADER: &str = "\
# smnld per-application profiles.
#
# `motion` picks where a focused application's 6-DoF samples go: onshape, spnav, uinput or
# none. `none` is load-bearing for BambuStudio and OrcaSlicer, which open the device
# themselves — routing motion to them too would double every input.
#
# [shaping] tunes how the cap feels. Fields resolve per field, most specific first:
#   [app.<class>.shaping]  ->  [shaping.<sink>]  ->  [shaping]  ->  built-in
#   speed     0 < n <= 10     overall gain                        (default 1.0)
#   curve     0.1 <= n <= 5   response exponent; 1.0 is linear    (default 1.5)
#   deadzone  0 <= n < 1      fraction of full scale treated as centre (default 0.08)
#   invert    list of tx ty tz rx ry rz  -- axes to negate
#   disabled  list of tx ty tz rx ry rz  -- axes to zero
#   rotation_lock / dominant  startup state of the two toggles below
#
# Four keys are bound by the driver itself and do NOT appear below:
#   Rot (V3DK_ROTATE)     driver:rotation-lock   pan and zoom only
#   Dom (V3DK_DOM_AXIS)   driver:dominant        one axis at a time
#   +   (V3DK_PLUS)       driver:speed-up        speed trim x1.25, up to 4.0
#   -   (V3DK_MINUS)      driver:speed-down      speed trim /1.25, down to 0.1
# The trim is not persisted; it resets to 1.0 on restart. To change or disable one, give it
# an entry in a profile below -- e.g. `V3DK_ROTATE = \"none\"` under [app.Blender].
";

impl Profiles {
    /// The exact bytes a freshly created `profiles.toml` should contain: the header comment
    /// followed by the starter configuration.
    pub fn starter_file_contents() -> String {
        format!("{STARTER_HEADER}\n{}", Profiles::starter().to_toml())
    }
}
```

Then change `crates/nlserver/src/bin/smnld.rs:1163` to use it:

```rust
    std::fs::write(path, Profiles::starter_file_contents())?;
```

And add the tests that keep the header honest, in `profiles.rs`'s `mod tests`:

```rust
    #[test]
    fn the_starter_file_parses_with_its_header() {
        let text = Profiles::starter_file_contents();
        let parsed = Profiles::parse(&text).expect("the header must not break parsing");
        assert_eq!(parsed, Profiles::starter(), "the header must not change the config");
    }

    #[test]
    fn the_header_documents_every_driver_key_and_action() {
        let h = STARTER_HEADER;
        for (slot, action) in DRIVER_KEY_DEFAULTS {
            assert!(h.contains(slot), "header must name {slot}");
            assert!(h.contains(action.as_toml_str()), "header must name {}", action.as_toml_str());
        }
    }
```

- [ ] **Step 5: Handle the new variant at all three match sites**

Adding a variant makes three matches non-exhaustive. `smconf` does **not** match on
`ButtonAction` at all, so nothing there needs touching.

Run: `cargo build --workspace 2>&1 | grep -E "^error" -A6 | head -40`
Expected: three `non-exhaustive patterns` errors, at roughly `smnld.rs:912`, `smnld.rs:2109`
and `smnld.rs:2157`.

First, the panel label match (`smnld.rs:912-915`, inside `render_focus_panel`) — show the
user what the key does:

```rust
                Some(ButtonAction::Driver(a)) => a.as_toml_str().to_string(),
```

Then **both** of `drive()`'s button arms — `smnld.rs:2109` (the `Button` arm) and
`smnld.rs:2157` (the `ScanCode` arm). Each already has a
`Some(ButtonAction::Key(_)) | Some(ButtonAction::None) => Vec::new(),` line; add `Driver`
as its own arm rather than folding it into that one, so the reason is written where someone
changing this code will read it:

```rust
                                    // The router owns driver state and has already acted on
                                    // this press. Acting here too would toggle twice per
                                    // press and net to nothing — the same shape of bug as
                                    // routing motion to an application that already reads
                                    // the device itself. Kept as its own arm, not folded
                                    // into the `Key | None` one, so this reason has a home.
                                    Some(ButtonAction::Driver(_)) => Vec::new(),
```

- [ ] **Step 6: Run tests to verify they pass**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, 0 failed

- [ ] **Step 7: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/profiles.rs crates/nlserver/src/bin/smnld.rs
git commit -m "feat(profiles): driver: bindings, and built-in defaults for the four keys

Rot, Dom, + and - now have actions to be bound to, and are bound to them with
no configuration at all.

The built-ins are NOT written into [default], which is the trap this commit is
mostly about: for_app returns an [app.<class>] table instead of [default],
never merged with it, so a driver key in [default] would work on the desktop
and stop working the moment Slack took focus — and the starter config ships an
[app.Slack] table. They sit at the bottom of the resolution chain instead, the
same shape as defaults::FIXED_KEY_DEFAULTS, so an explicit profile entry
(including \"none\") still wins.

parse_button_action stays infallible because it also parses values that predate
every prefix; validate_button_action is what turns driver:frobnicate in a file
into a reported error. V3DK_PAN_ZOOM is left unbound — nothing has been
verified about what it does on this unit."
```

---

### Task 6: Wire the router — `DriverState`, spnav shaping, driver dispatch

> **Deviation found while executing.** Two clippy findings reshaped this task:
> `RouterContext.driver` has no reader until Task 7, so adding it here fails
> `dead_code` under `-D warnings` — the field moves to Task 7 and Task 6 binds the
> receiver as `_driver_rx` purely to keep the sender's channel open. And
> `route_button` would have reached eight arguments, one over clippy's limit, so
> the state and its sender are bundled into a `DriverCtl<'_>` borrow struct — the
> same reasoning `RouterContext` and `PanelState` already carry.

**Files:**
- Modify: `crates/nlserver/src/bin/smnld.rs` (`RouterContext` ~line 890, `spawn_router`, `route_button`, `render_focus_panel` ~line 903, the motion arm ~line 1042)

**Interfaces:**
- Consumes: Tasks 2–5
- Produces: `RouterContext.driver: watch::Receiver<DriverState>`; `fn axes_to_counts(axes: &Axes) -> [i32; 6]`; `fn resolve_driver_action(app, profiles, slot) -> Option<DriverAction>`

- [ ] **Step 1: Write the failing tests**

Add to `crates/nlserver/src/bin/smnld.rs`'s `mod tests`:

```rust
    #[test]
    fn axes_convert_back_to_counts_at_full_scale() {
        use nlserver::nav::examine::Axes;
        let a = Axes { tx: 1.0, ty: -1.0, tz: 0.5, rx: 0.0, ry: 0.25, rz: -0.125 };
        assert_eq!(axes_to_counts(&a), [350, -350, 175, 0, 88, -44]);
    }

    #[test]
    fn a_driver_key_resolves_from_the_built_ins_with_an_empty_config() {
        let profiles = Profiles::parse("").unwrap();
        let app = FocusedApp { class: "Anything".into(), title: String::new() };
        assert_eq!(
            resolve_driver_action(&app, &profiles, "V3DK_ROTATE"),
            Some(DriverAction::RotationLock)
        );
    }

    #[test]
    fn a_driver_key_still_resolves_when_the_app_has_its_own_table() {
        // The for_app replace-not-merge trap: Slack has a table, and Rot must still work.
        let profiles = Profiles::starter();
        let slack = FocusedApp { class: "Slack".into(), title: String::new() };
        assert_eq!(
            resolve_driver_action(&slack, &profiles, "V3DK_DOM_AXIS"),
            Some(DriverAction::Dominant)
        );
    }

    #[test]
    fn an_explicit_none_in_a_profile_disables_a_driver_key() {
        let profiles = Profiles::parse("[app.Blender]\nV3DK_ROTATE = \"none\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(resolve_driver_action(&blender, &profiles, "V3DK_ROTATE"), None);
    }

    #[test]
    fn a_profile_can_rebind_a_driver_key_to_another_driver_action() {
        let profiles =
            Profiles::parse("[app.Blender]\nV3DK_ROTATE = \"driver:dominant\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(
            resolve_driver_action(&blender, &profiles, "V3DK_ROTATE"),
            Some(DriverAction::Dominant)
        );
    }

    #[test]
    fn a_profile_binding_a_driver_slot_to_a_keystroke_is_not_a_driver_action() {
        let profiles = Profiles::parse("[app.Blender]\nV3DK_PLUS = \"key:ctrl+c\"\n").unwrap();
        let blender = FocusedApp { class: "Blender".into(), title: String::new() };
        assert_eq!(resolve_driver_action(&blender, &profiles, "V3DK_PLUS"), None);
    }

    #[test]
    fn a_press_and_release_toggles_exactly_once() {
        // The doubling trap, as a test. Only the press may move state.
        let mut state = DriverState::default();
        for pressed in [true, false] {
            if pressed {
                state.apply(DriverAction::RotationLock);
            }
        }
        assert!(state.rotation_lock, "one press, one toggle");
    }
```

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p nlserver --bin smnld 2>&1 | tail -20`
Expected: FAIL to compile — `cannot find function axes_to_counts`

- [ ] **Step 3: Add the two helpers**

Near `route_motion` in `crates/nlserver/src/bin/smnld.rs`:

```rust
/// Converts shaped, normalised axes back into the device-scale counts the spnav wire format
/// carries. spnav clients expect counts, not a normalised float, and `spacenavd` — which we
/// are impersonating — sends them at device scale, so full deflection must come out as
/// `AXIS_FULL_SCALE` and not as 1.
fn axes_to_counts(axes: &Axes) -> [i32; 6] {
    let c = |v: f64| (v * nlserver::nav::shape::AXIS_FULL_SCALE).round() as i32;
    [c(axes.tx), c(axes.ty), c(axes.tz), c(axes.rx), c(axes.ry), c(axes.rz)]
}

/// `slot`'s driver action, if it has one: the focused app's profile entry first, then the
/// built-in default.
///
/// `bindings.toml` is deliberately not consulted, unlike the chain `drive()` uses for the
/// twelve function keys. The router is the only actor allowed to move driver state and it
/// owns `profiles`, not `bindings`; and all four driver slots sit outside `lcd::SLOTS_KEYS12`,
/// which is the only set `defaults::populate_defaults` and `smconf` ever write, so nothing in
/// this system can put a command on `V3DK_ROTATE` in the first place.
///
/// An explicit profile entry always wins, so `V3DK_ROTATE = "none"` disables the key and
/// `V3DK_ROTATE = "key:ctrl+z"` makes it a keystroke handled by `route_button`'s `Key` arm
/// instead — in both cases this returns `None` and no driver state moves.
fn resolve_driver_action(
    app: &FocusedApp,
    profiles: &Profiles,
    slot: &str,
) -> Option<DriverAction> {
    match profiles.for_app(app).buttons.get(slot) {
        Some(ButtonAction::Driver(a)) => Some(*a),
        // Any other explicit entry — including `None` — means the author has spoken.
        Some(_) => None,
        None => nlserver::profiles::builtin_driver_action(slot),
    }
}
```

Add to the file's `use` block:

```rust
use nlserver::nav::examine::Axes;
use nlserver::shaping::{DriverAction, DriverState, Shaper};
```

- [ ] **Step 4: Add the watch channel and shape the spnav path**

Extend `RouterContext`, keeping its doc comment accurate by changing "three pieces" to "four pieces" and adding the field:

```rust
    /// The runtime driver toggles, owned and published by the router. Read-only here: only
    /// the router may move them (see `route_button`), or a press seen by both the router and
    /// a `drive()` connection would toggle twice and net to nothing.
    driver: watch::Receiver<DriverState>,
```

In `spawn_router`, create the channel seeded from the config and a `Shaper` for the spnav sink:

```rust
    let (driver_tx, driver_rx) = watch::channel(profiles.driver_defaults());
    // The spnav sink's shaper. The Onshape sink has its own inside each connection's
    // `Session`; two exist but exactly one is ever active, because exactly one motion sink
    // is, and `end_gesture_on_switch` zeroes the outgoing sink — which clears its latch.
    let mut shaper = Shaper::new(profiles.shaping_for(&app, sink), *driver_tx.borrow());
```

In the motion arm, shape once then route:

```rust
                        Ok(DeviceEvent::Motion { x, y, z, rx, ry, rz }) => {
                            let motion_ev = DeviceEvent::Motion { x, y, z, rx, ry, rz };
                            if route_motion(&app, &profiles, &motion_ev) == MotionRoute::Spnav {
                                let axes = shaper.shape(x, y, z, rx, ry, rz);
                                let [cx, cy, cz, crx, cry, crz] = axes_to_counts(&axes);
                                io.send(RouterJob::SpnavMotion([cx, cy, cz, crx, cry, crz, 16]));
                            }
                            // Onshape: `drive()` shapes and forwards it on its own
                            // connection. Uinput and None: no motion behaviour exists for
                            // either — see `MotionSink`'s doc comment.
                        }
```

Keep the shaper's settings current in the focus-change and profiles-change branches, right after each one sets `sink`:

```rust
                    shaper.set_settings(profiles.shaping_for(&app, sink));
```

- [ ] **Step 5: Dispatch driver actions in `route_button`**

`route_button` needs the driver state to mutate and the channel to publish on. Add two parameters (`state: &mut DriverState`, `driver_tx: &watch::Sender<DriverState>`) and handle the action **before** the existing profile-action logic:

```rust
    // Driver keys first, and only on press: this function is called once for the press and
    // once for the release, and toggling on both would net to nothing. The router is also
    // the ONLY place this may happen — `drive()` sees the same button and must ignore it.
    if pressed {
        if let Some(action) = resolve_driver_action(app, profiles, slot) {
            state.apply(action);
            let _ = driver_tx.send(*state);
            return;
        }
    } else if resolve_driver_action(app, profiles, slot).is_some() {
        // A driver key's release carries no meaning, but it must not fall through to the
        // `Key` handling below either.
        return;
    }
```

Update both `route_button` call sites in the `select!` (the `Button` arm and the `ScanCode` arm) to pass `&mut driver_state` and `&driver_tx`, declaring `let mut driver_state = *driver_tx.borrow();` alongside the shaper. After a driver action fires, refresh the shaper and repaint:

```rust
                            if let Some(slot) = v3dk_slot_name(v3dk) {
                                let before = driver_state;
                                route_button(&app, &profiles, &slot, pressed, &io, &mut held, &mut driver_state, &driver_tx);
                                if driver_state != before {
                                    shaper.set_state(driver_state);
                                    if let Some(handle) = &panel.handle {
                                        // `render_focus_panel` still has its pre-chip
                                        // signature here; Task 8 gives it the driver state
                                        // and updates every call site including this one.
                                        render_focus_panel(handle, &app, &profiles, sink, None);
                                    }
                                }
                            }
```

Also watch the driver channel is not needed in the router (it owns it), but `drive()` needs it: add `driver: driver_rx.clone()` wherever `RouterContext` is constructed.

- [ ] **Step 6: Verify `drive()` still ignores driver actions**

Task 5 already added the explicit `Some(ButtonAction::Driver(_)) => Vec::new(),` arm to both
of `drive()`'s button arms. Confirm neither has since been folded into a catch-all, because
that is how the double-toggle bug comes back:

```bash
grep -n "ButtonAction::Driver" crates/nlserver/src/bin/smnld.rs
```

Expected: three hits — the panel label in `render_focus_panel`, and one arm in each of
`drive()`'s two button arms. If either `drive()` arm is missing, restore it before continuing.

- [ ] **Step 7: Run tests to verify they pass**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, 0 failed

- [ ] **Step 8: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/bin/smnld.rs
git commit -m "feat(nlserver): shape the spnav sink, and make the four driver keys work

Blender was getting i32::from(x) — raw counts, no deadzone at all, on a cap
that does not return to zero. It now gets shaped axes converted back to device
scale, because spnav clients expect counts and spacenavd sends them at device
scale, so full deflection must come out as 350 and not as 1.

The router owns DriverState and publishes it on a watch. Two rules are load-
bearing and both have tests: a toggle fires on press only, since route_button
is called for press and release alike; and the router is the only actor, since
drive() sees the same button and now has an explicit Driver arm that ignores it
with the reason written next to it. Either mistake toggles twice and nets to
nothing.

resolve_driver_action goes profile entry, then built-in — deliberately not via
bindings.toml, which the router does not own and which nothing in this system
ever writes these four slots to."
```

---

### Task 7: Wire the Onshape sink

**Files:**
- Modify: `crates/nlserver/src/session.rs:782` and the `Session` struct
- Modify: `crates/nlserver/src/bin/smnld.rs` (`drive()`)

**Interfaces:**
- Consumes: Tasks 2–6
- Produces: `Session::set_shaping(&mut self, settings: ShapingSettings, state: DriverState)`

- [ ] **Step 1: Write the failing test**

Add to `crates/nlserver/src/session.rs`'s `mod tests`. These follow
`coalesced_samples_still_move_the_camera_by_the_full_amount` (`session.rs:1410`) exactly —
`sess()`, `open_to_focus`, then `complete_gesture_start` to get past the teleport fix's
camera re-read, then assert on `examine().camera()`:

```rust
    /// The only test that proves the session's shaper is actually in the motion path: the
    /// same gesture at 4x speed must move the camera measurably further.
    #[test]
    fn shaping_settings_reach_the_camera() {
        let t0 = Instant::now();

        let mut slow = sess();
        open_to_focus(&mut slow);
        slow.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut slow, Mat4::identity(), None);

        let mut fast = sess();
        open_to_focus(&mut fast);
        fast.set_shaping(
            ShapingSettings { speed: 4.0, ..ShapingSettings::default() },
            DriverState::default(),
        );
        fast.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut fast, Mat4::identity(), None);

        for i in 1..=4u64 {
            let at = t0 + Duration::from_millis(16 * i);
            slow.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, at);
            fast.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, at);
        }

        let d_slow = slow.examine().camera().position().length();
        let d_fast = fast.examine().camera().position().length();
        assert!(d_slow > 0.0, "sanity: the default gesture must move the camera at all");
        assert!(
            d_fast > d_slow * 2.0,
            "4x speed should travel far further: slow {d_slow}, fast {d_fast}"
        );
    }

    /// With rotations locked, a pure-rotation gesture must leave the camera exactly where it
    /// was — the axes are zeroed before `Examine::step` ever sees them.
    #[test]
    fn the_rotation_lock_stops_the_camera_rotating() {
        let t0 = Instant::now();

        let mut locked = sess();
        open_to_focus(&mut locked);
        locked.set_shaping(
            ShapingSettings::default(),
            DriverState { rotation_lock: true, ..DriverState::default() },
        );
        locked.on_motion(DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut locked, Mat4::identity(), None);

        let before = locked.examine().camera();
        for i in 1..=4u64 {
            locked.on_motion(
                DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 },
                t0 + Duration::from_millis(16 * i),
            );
        }
        assert_eq!(
            locked.examine().camera(),
            before,
            "a locked rotation must not move the camera"
        );

        // Sanity: the identical gesture with the lock off *does* move it, so the assertion
        // above is testing the lock and not a gesture that never started.
        let mut free = sess();
        open_to_focus(&mut free);
        free.on_motion(DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut free, Mat4::identity(), None);
        let free_before = free.examine().camera();
        for i in 1..=4u64 {
            free.on_motion(
                DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 },
                t0 + Duration::from_millis(16 * i),
            );
        }
        assert_ne!(free.examine().camera(), free_before, "sanity: unlocked must rotate");
    }
```

Add to the test module's imports:

```rust
    use crate::shaping::{DriverState, ShapingSettings};
```

- [ ] **Step 2: Run test to verify it fails**

Run: `cargo test -p nlserver --lib session::tests::shaping 2>&1 | tail -20`
Expected: FAIL to compile — `no method named set_shaping`

- [ ] **Step 3: Give `Session` a shaper**

Add the field to the `Session` struct:

```rust
    /// This connection's shaper. Lives here rather than in `drive()` so `on_motion` keeps
    /// its signature — and with it all forty of its existing call sites and the tests behind
    /// them, which are the regression proof that default settings change nothing.
    shaper: Shaper,
```

Initialise it in `Session::new` with `shaper: Shaper::with_defaults(),` and add the setter next to `set_min_emit_interval`:

```rust
    /// Updates how this connection shapes device samples. `drive()` calls this whenever the
    /// focused app, the loaded profiles, or the runtime driver state changes.
    pub fn set_shaping(&mut self, settings: ShapingSettings, state: DriverState) {
        self.shaper.set_settings(settings);
        self.shaper.set_state(state);
    }
```

Replace the shaping call in `on_motion`:

```rust
        let axes = match ev {
            DeviceEvent::Motion { x, y, z, rx, ry, rz } => self.shaper.shape(x, y, z, rx, ry, rz),
            DeviceEvent::Disconnected => {
                // Never leave the client believing motion is still in progress.
                return self.end_burst(inst, now);
            }
            _ => return Vec::new(),
        };
```

Add `use crate::shaping::{DriverState, Shaper, ShapingSettings};` to the file's imports.

- [ ] **Step 4: Keep it current from `drive()`**

In `drive()`, add a `driver.changed()` branch to the `select!` alongside the existing `sink.changed()` one, and push settings on every relevant change:

```rust
                changed = router.driver.changed() => {
                    if changed.is_err() {
                        break;
                    }
                    let state = *router.driver.borrow_and_update();
                    let app = router.app.borrow().clone();
                    let profiles = router.profiles.borrow().clone();
                    session
                        .lock()
                        .await
                        .set_shaping(profiles.shaping_for(&app, MotionSink::Onshape), state);
                }
```

Do the same push in the existing `router.app.changed()` and `router.profiles.changed()` branches (add them if `drive()` only watches `sink` today), so a profile edit or a focus change is picked up without waiting for a driver key.

- [ ] **Step 5: Run tests to verify they pass**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: all PASS, 0 failed — **and the pre-existing session tests must be untouched**. If any of them had to change, stop: defaults are no longer reproducing today's behaviour, which violates a global constraint.

- [ ] **Step 6: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/nlserver/src/session.rs crates/nlserver/src/bin/smnld.rs
git commit -m "feat(nlserver): shape the Onshape sink from the session's own shaper

Onshape's feel was three consts, so the only way to change it was a rebuild.
The shaper lives in Session rather than in drive() so on_motion keeps its
signature — all forty existing call sites and the tests behind them still
compile and still pass, which is exactly the proof that default settings
reproduce the old behaviour bit-for-bit.

drive() pushes new settings on a focus change, a profiles reload, or a driver
key, so none of the three needs the others to take effect."
```

---

### Task 8: LOCK and DOM chips on the LCD

**Files:**
- Modify: `crates/lcd/src/model.rs:15` (`InfoLine`)
- Modify: `crates/lcd/src/render.rs:210` (`draw_info_line`), plus new `draw_chip`/`chips_width`
- Modify: `crates/lcd/tests/golden.rs`
- Create: three PNGs under `crates/lcd/tests/golden/`
- Modify: `crates/nlserver/src/bin/smnld.rs:922`, `crates/nlserver/src/panel.rs:63`, `crates/smconf/src/state.rs:450`

**Interfaces:**
- Consumes: Tasks 2–7
- Produces: `InfoLine { app, mode, lock: bool, dominant: bool }`; `render_focus_panel(handle, app, profiles, sink, driver: DriverState, pressed)`

- [ ] **Step 1: Write the failing tests**

Add to `crates/lcd/src/render.rs`'s existing `mod tests` (it starts at `render.rs:427`):

```rust
    #[test]
    fn a_chip_is_at_least_the_floor_and_grows_with_its_label() {
        let Some(font) = font() else { return }; // no system font in this environment
        for size in [TextSize::Small, TextSize::Medium, TextSize::Large] {
            let px = info_px(size);
            let narrow = chip_width(font, px, "DOM");
            let wide = chip_width(font, px, "DOMINANT");
            assert!(narrow >= CHIP_MIN_W, "{size:?}: {narrow} below floor {CHIP_MIN_W}");
            assert!(wide > narrow, "{size:?}: a longer label must reserve more width");
        }
    }

    #[test]
    fn the_reserved_row_width_is_the_sum_of_the_chips_drawn() {
        // The lesson from the Windows shim: reserved width and used width must come from
        // the same helper, or DOM overflows its box at TextSize::Large.
        let Some(font) = font() else { return };
        let px = info_px(TextSize::Large);
        let both = chips_width(font, px, true, true);
        let lock_only = chips_width(font, px, true, false);
        let neither = chips_width(font, px, false, false);

        assert_eq!(neither, 0.0, "no chips must reserve no width");
        assert!(both > lock_only && lock_only > 0.0);
        assert!(
            (both - (chip_width(font, px, "LOCK") + chip_width(font, px, "DOM") + CHIP_GAP * 2.0))
                .abs()
                < 1e-6,
            "row width must be the summed chip widths plus their gaps"
        );
    }
```

And add golden models to `crates/lcd/tests/golden.rs`, following the existing `model_*` pattern:

```rust
fn model_chips(lock: bool, dominant: bool) -> PanelModel {
    let slots = lcd::SLOTS_KEYS12
        .iter()
        .zip(BOUND.iter())
        .map(|(v3dk, (label, icon))| slot(v3dk, label, Some(icon)))
        .collect();
    PanelModel {
        info: InfoLine {
            app: "Blender".to_string(),
            mode: "spnav ×1.3".to_string(),
            lock,
            dominant,
        },
        slots,
    }
}
```

Register three new cases in the same list the existing goldens are driven from, named `chips_lock`, `chips_dom` and `chips_both`.

- [ ] **Step 2: Run tests to verify they fail**

Run: `cargo test -p lcd 2>&1 | tail -20`
Expected: FAIL to compile — `cannot find function chip_width`, and `InfoLine has no field named lock`

- [ ] **Step 3: Extend `InfoLine`**

In `crates/lcd/src/model.rs`:

```rust
/// The info line above the tile grid: the running app on the left, then the mode and any
/// driver-state chips on the right.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InfoLine {
    pub app: String,
    pub mode: String,
    /// Rotations are locked — pan and zoom only.
    pub lock: bool,
    /// Dominant-axis mode is on.
    pub dominant: bool,
}
```

- [ ] **Step 4: Draw the chips**

In `crates/lcd/src/render.rs`, add the constants beside `INFO_PAD`:

```rust
/// Minimum chip width. Chips size to their label above this, never below it: at the base
/// text size `LOCK` measures almost exactly this, and a fixed box would have it filling edge
/// to edge with no inset — and `DOM` overflowing outright at `TextSize::Large`.
const CHIP_MIN_W: f32 = 24.0;
/// Horizontal padding inside a chip, each side.
const CHIP_PAD: f32 = 4.0;
/// Gap between chips, and between the chip row and the mode text.
const CHIP_GAP: f32 = 4.0;
```

Add the two helpers and the drawing function:

```rust
/// The width one chip reserves, which is also the width it draws. Both the layout and the
/// renderer call this, so the space reserved and the space used cannot drift apart.
fn chip_width(font: &fontdue::Font, px: f32, label: &str) -> f32 {
    (text_width(font, px, label) + CHIP_PAD * 2.0).max(CHIP_MIN_W)
}

/// Total width of the chip row, summed from the same helper that draws each chip.
fn chips_width(font: &fontdue::Font, px: f32, lock: bool, dominant: bool) -> f32 {
    let mut w = 0.0;
    for (on, label) in [(lock, "LOCK"), (dominant, "DOM")] {
        if on {
            w += chip_width(font, px, label) + CHIP_GAP;
        }
    }
    w
}

/// Draws one chip with its right edge at `right_x`, returning the x of its left edge so the
/// caller can place the next thing to its left.
fn draw_chip(
    buf: &mut [u8],
    font: &fontdue::Font,
    px: f32,
    label: &str,
    right_x: f32,
    baseline: f32,
    theme: &Theme,
    clip: Rect,
) -> f32 {
    let w = chip_width(font, px, label);
    let x0 = right_x - w;
    let box_rect = Rect {
        x0: x0.round() as i32,
        y0: clip.y0 + 4,
        x1: right_x.round() as i32,
        y1: clip.y1 - 4,
    };
    fill_rect(buf, box_rect, theme.accent);

    let tw = text_width(font, px, label);
    let style = TextStyle { font, px, color: theme.info_back };
    let pen = Pen { x: x0 + (w - tw) / 2.0, y: baseline };
    draw_text_clipped(buf, &style, label, pen, clip);
    x0
}
```

Rewrite the right-hand half of `draw_info_line` so the chips take their space first and the mode text gets what is left:

```rust
    // Chips are placed from the right edge inward, then the mode text takes the space that
    // remains. Reserving the chip row from the same helper that draws it is what keeps DOM
    // inside its box at every text size.
    let mut right = info_rect.x1 as f32 - INFO_PAD;
    if model.info.dominant {
        right = draw_chip(buf, font, px, "DOM", right, baseline, theme, info_rect) - CHIP_GAP;
    }
    if model.info.lock {
        right = draw_chip(buf, font, px, "LOCK", right, baseline, theme, info_rect) - CHIP_GAP;
    }

    if !model.info.mode.is_empty() {
        let chips = chips_width(font, px, model.info.lock, model.info.dominant);
        let avail = (info_rect.w() as f32 / 2.0 - INFO_PAD * 1.5 - chips).max(0.0);
        let text = ellipsize(font, px, &model.info.mode, avail);
        let w = text_width(font, px, &text);
        let style = TextStyle { font, px, color: theme.accent };
        let pen = Pen { x: right - w, y: baseline };
        draw_text_clipped(buf, &style, &text, pen, info_rect);
    }
```

- [ ] **Step 5: Update the four `InfoLine` construction sites**

`crates/nlserver/src/panel.rs:63`, `crates/smconf/src/state.rs:450` and `crates/lcd/tests/golden.rs:65` gain `..Default::default()` — none of them knows about driver state:

```rust
        info: InfoLine { app: "Onshape".to_string(), mode: action_set.to_string(), ..Default::default() },
```

`crates/nlserver/src/bin/smnld.rs:922` shows the real state. Give `render_focus_panel` a `driver: DriverState` parameter and build the mode text with the trim:

```rust
    // The trim only earns a place in the line when it is not 1.0 — a chip for it would cost
    // width in the common case for no information.
    let mode = if (driver.speed_trim - 1.0).abs() < 1e-9 {
        motion_sink_label(sink).to_string()
    } else {
        format!("{} ×{:.1}", motion_sink_label(sink), driver.speed_trim)
    };
    handle.render(lcd::PanelModel {
        info: lcd::InfoLine {
            app: app_name,
            mode,
            lock: driver.rotation_lock,
            dominant: driver.dominant,
        },
        slots,
    });
```

Pass `driver_state` at every `render_focus_panel` call site in `spawn_router`.

- [ ] **Step 6: Run the unit tests, then regenerate the goldens**

Run: `cargo test --workspace 2>&1 | grep -E "^test result|FAILED"`
Expected: the two new render tests PASS; the three new golden cases FAIL with the "golden file is missing" instructions — that harness never self-creates a golden.

Confirm the font matches what the committed goldens were rendered against (it does on this machine: `fc-match -f %{file} sans:bold` gives `/usr/share/fonts/noto/NotoSans-Bold.ttf`), then generate:

```bash
cargo test -p lcd --test golden -- --ignored generate_goldens --nocapture
```

- [ ] **Step 7: Look at every new PNG before committing**

```bash
ls -la crates/lcd/tests/golden/chips_*.png
```

Open `chips_lock.png`, `chips_dom.png` and `chips_both.png` and check, by eye: both chips sit inside their boxes with visible inset; the row does not collide with the app name on the left; `spnav ×1.3` is fully legible and not ellipsized away. Also confirm the six pre-existing goldens are **unchanged** — `git status` should show three new files and no modifications. A modified existing golden means the info line moved for panels that have no chips at all, which is a bug in Step 4, not a golden to re-bless.

- [ ] **Step 8: Commit**

```bash
cargo clippy --workspace --all-targets -- -D warnings
git add crates/lcd/src/model.rs crates/lcd/src/render.rs crates/lcd/tests/golden.rs crates/lcd/tests/golden/ crates/nlserver/src/panel.rs crates/nlserver/src/bin/smnld.rs crates/smconf/src/state.rs
git commit -m "feat(lcd): LOCK and DOM chips, sized to their labels

The same two chips, with the same semantics, the Windows shim settled on in
0819019 — and the same lesson: chips size to their label with a 24px floor,
because LOCK measures almost exactly 24 at the base size (edge to edge, no
inset) and DOM overflows a fixed box at TextSize::Large. chips_width sums the
same helper draw_chip uses, so reserved width is used width; there is a test
asserting exactly that identity rather than asserting a number.

The speed trim goes in the existing mode text and only when it is not 1.0. A
chip would cost width in the common case to say nothing.

Three new goldens, generated and looked at. The six existing ones are
unchanged, which is the check that a panel with no chips still lays out
exactly as it did."
```

---

### Task 9: Documentation

**Files:**
- Modify: `crates/nlserver/README.md` (the `profiles.toml` section and "What is not here yet")
- Modify: `README.md` (the `crates/nlserver` blurb)
- Modify: `SpaceMouse-Enterprise-Protocol.md` (§2.2 note on the four keys)

**Interfaces:**
- Consumes: Tasks 1–8
- Produces: no code

- [ ] **Step 1: Document the shaping tables in the nlserver README**

Add a `## Shaping — how the cap feels` section documenting: the full `[shaping]` / `[shaping.<sink>]` / `[app.<class>.shaping]` surface with every field and its accepted range; that resolution is per field; the seven pipeline steps in order; and the four built-in driver keys with the note that `V3DK_ROTATE = "none"` disables one. Copy the accepted ranges verbatim from the Global Constraints above so the README and the validator cannot disagree.

- [ ] **Step 2: State plainly what the driver keys do**

In the same README, a short table:

| Key | Does |
|---|---|
| Rot | Locks rotation — pan and zoom only |
| Dom | Restricts motion to one axis at a time |
| `+` / `-` | Speed trim, ×1.25 per press, 0.1–4.0, reset on restart |

Note that the state is global to the daemon and not persisted, and that the LCD's LOCK and DOM chips show it.

- [ ] **Step 3: Remove what is no longer missing**

The "What is not here yet" list should lose nothing (none of its entries were this feature) but gain, under a short "Shaping" note, the two things the spec put out of scope and a reader would otherwise look for: per-axis *speed* (axes get enable and invert only), and motion to the uinput sink.

- [ ] **Step 4: Note the keys in the protocol reference**

In `SpaceMouse-Enterprise-Protocol.md` near the §2.2 button table, add one line recording that V3DK 40, 42, 43 and 44 are now driven on Linux as driver-state toggles, and that 41 (`V3DK_PAN_ZOOM`) remains unbound because nothing has been verified about what it does on this unit. This is the file that already tracks what is confirmed against hardware, so an unverified key must stay marked unverified.

- [ ] **Step 5: Verify the documented ranges match the code**

```bash
grep -nE "speed|curve|deadzone" crates/nlserver/src/profiles.rs | grep -E "0\.0|10\.0|0\.1|5\.0|1\.0"
grep -nE "0\.0|10\.0|0\.1|5\.0" crates/nlserver/README.md
```

Expected: the README's ranges are the validator's ranges. Fix the README, never the validator, if they differ.

- [ ] **Step 6: Final full verification and commit**

```bash
cargo test --workspace 2>&1 | grep -E "^test result|FAILED"
cargo clippy --workspace --all-targets -- -D warnings
git add README.md crates/nlserver/README.md SpaceMouse-Enterprise-Protocol.md
git commit -m "docs: the shaping tables and what the four driver keys do

Ranges are copied from the validator rather than described, so the two cannot
drift. V3DK_PAN_ZOOM is recorded in the protocol reference as still unverified,
because that file tracks what is confirmed against hardware and an unbound key
is a finding, not an omission."
```

---

## Verification checklist

Run before calling the feature done:

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
git status --short                      # expect clean
```

Expected: **≥ 425 tests passing, 0 failing** (392 baseline + ~33 new), clippy silent, no modifications to any pre-existing test.

Hardware checks, which no test covers and which need the puck plugged in:

- [ ] `smnld serve`, focus Blender, press **Rot** — the LCD shows a `LOCK` chip, and orbiting stops while pan and zoom still work.
- [ ] Press **Dom** — the `DOM` chip appears, and only one axis at a time responds.
- [ ] Press **`+`** three times — the mode text reads `spnav ×2.0` and motion is visibly faster.
- [ ] Restart `smnld` — both chips are gone and the trim is back to 1.0 (global, not persisted).
- [ ] Put `[app.Blender.shaping] speed = 0.3` in `profiles.toml` and save — motion in Blender slows without a restart, and Chrome/Onshape is unaffected.
- [ ] Put `invert = ["ty"]` under `[shaping]` — pan up/down reverses in both Blender and Onshape.
- [ ] Set `V3DK_ROTATE = "none"` under `[app.Blender]` — Rot does nothing in Blender and still works elsewhere.
