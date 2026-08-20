//! Driver *policy*: how a raw device sample is shaped before it reaches any sink.
//!
//! This is deliberately not part of `nav`, which is camera mathematics. Everything here is
//! pure — no I/O, no async, no device access — so the whole of it, including the pipeline in
//! [`Shaper`], is testable with no hardware and no compositor.

use crate::error::{Error, Result};
use crate::nav::examine::Axes;
use crate::nav::shape::{DEADZONE, RESPONSE_EXP};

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
}
