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

/// A per-axis multiplier applied on top of the global speed — the Linux equivalent of the
/// Windows profile's per-`<Axis>` `<Output><Scale>` (e.g. `Rz` at 1.68 while the rest stay
/// 1.0). Default 1.0 on every axis, so a config that sets none feels exactly as it did before
/// this existed. Floats rather than an `AxisSet`'s bools, because a scale is a magnitude.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AxisScales {
    tx: f64,
    ty: f64,
    tz: f64,
    rx: f64,
    ry: f64,
    rz: f64,
}

impl Default for AxisScales {
    fn default() -> Self {
        Self { tx: 1.0, ty: 1.0, tz: 1.0, rx: 1.0, ry: 1.0, rz: 1.0 }
    }
}

impl AxisScales {
    pub fn get(&self, ax: Axis) -> f64 {
        match ax {
            Axis::Tx => self.tx,
            Axis::Ty => self.ty,
            Axis::Tz => self.tz,
            Axis::Rx => self.rx,
            Axis::Ry => self.ry,
            Axis::Rz => self.rz,
        }
    }

    pub fn set(&mut self, ax: Axis, v: f64) {
        match ax {
            Axis::Tx => self.tx = v,
            Axis::Ty => self.ty = v,
            Axis::Tz => self.tz = v,
            Axis::Rx => self.rx = v,
            Axis::Ry => self.ry = v,
            Axis::Rz => self.rz = v,
        }
    }

    /// True when every axis is still 1.0 — used to keep an all-default scale out of a written
    /// config file, exactly as `AxisSet::is_empty` keeps an empty set out.
    pub fn is_default(&self) -> bool {
        AXIS_ORDER.into_iter().all(|a| self.get(a) == 1.0)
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
    pub scale: AxisScales,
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
            scale: AxisScales::default(),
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
    /// Every action, for exhaustive error messages and tests.
    pub const ALL: [DriverAction; 4] = [
        DriverAction::RotationLock,
        DriverAction::Dominant,
        DriverAction::SpeedUp,
        DriverAction::SpeedDown,
    ];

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
}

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
        // and change the deadzone's effective width. The global gain (config speed × the
        // runtime trim) and the per-axis scale multiply together here — the Windows model of
        // an overall scale times each axis's own `<Output><Scale>`.
        let gain = self.settings.speed * self.state.speed_trim;
        let scale = self.settings.scale;
        if gain != 1.0 || !scale.is_default() {
            for ax in AXIS_ORDER {
                let v = ax.get(&axes);
                ax.set(&mut axes, v * gain * scale.get(ax));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn axis_names_round_trip_in_order() {
        for ax in AXIS_ORDER {
            assert_eq!(Axis::from_name(ax.name()), Some(ax));
        }
        assert_eq!(AXIS_ORDER.map(|a| a.name()), ["tx", "ty", "tz", "rx", "ry", "rz"]);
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
        let rot: Vec<_> =
            AXIS_ORDER.iter().filter(|a| a.is_rotation()).map(|a| a.name()).collect();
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
        for a in DriverAction::ALL {
            assert_eq!(DriverAction::from_toml_str(a.as_toml_str()), Some(a));
        }
        assert_eq!(DriverAction::from_toml_str("nope"), None);
    }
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

    #[test]
    fn per_axis_scale_multiplies_only_that_axis() {
        // The Windows model: overall speed times each axis's own scale. Rz at 1.68 (the
        // harvested Onshape profile's value) must come out 1.68x tx for the same deflection.
        let mut scale = AxisScales::default();
        scale.set(Axis::Rz, 1.68);
        let settings = ShapingSettings { scale, ..ShapingSettings::default() };
        let mut sh = with(settings, DriverState::default());
        let a = sh.shape(300, 0, 0, 0, 0, 300);
        assert!((a.rz.abs() / a.tx.abs() - 1.68).abs() < 1e-9, "rz should be 1.68x tx: {a:?}");
    }

    #[test]
    fn per_axis_scale_composes_with_global_speed() {
        let mut scale = AxisScales::default();
        scale.set(Axis::Tx, 2.0);
        let settings = ShapingSettings { speed: 3.0, scale, ..ShapingSettings::default() };
        let mut sh = with(settings, DriverState::default());
        let plain = Shaper::with_defaults().shape(200, 0, 0, 0, 0, 0);
        let a = sh.shape(200, 0, 0, 0, 0, 0);
        assert!((a.tx - plain.tx * 3.0 * 2.0).abs() < 1e-9, "tx should be speed x scale: {a:?}");
    }
}
