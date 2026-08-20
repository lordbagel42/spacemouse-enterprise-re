/// Logical full-scale of one axis, from the HID descriptor: -350 ..= +350.
pub const AXIS_FULL_SCALE: f64 = 350.0;
/// Fraction of full scale treated as centre. The cap does not return to exactly zero.
pub const DEADZONE: f64 = 0.08;
/// Above 1.0 this gives finer control near centre and full authority at the stops.
pub const RESPONSE_EXP: f64 = 1.5;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_is_dead() {
        assert_eq!(shape_axis(0, DEADZONE, RESPONSE_EXP), 0.0);
    }

    #[test]
    fn inside_the_deadzone_is_dead() {
        // 8% of 350 is 28 counts; 20 is comfortably inside.
        assert_eq!(shape_axis(20, DEADZONE, RESPONSE_EXP), 0.0);
        assert_eq!(shape_axis(-20, DEADZONE, RESPONSE_EXP), 0.0);
    }

    #[test]
    fn full_deflection_is_unity() {
        assert!((shape_axis(350, DEADZONE, RESPONSE_EXP) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-350, DEADZONE, RESPONSE_EXP) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn beyond_full_scale_clamps() {
        assert!((shape_axis(1400, DEADZONE, RESPONSE_EXP) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-1400, DEADZONE, RESPONSE_EXP) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn response_is_monotonic_and_sign_preserving() {
        let mut prev = 0.0;
        for raw in 29..=350 {
            let v = shape_axis(raw, DEADZONE, RESPONSE_EXP);
            assert!(v > 0.0, "raw {raw} gave {v}");
            assert!(v >= prev, "not monotonic at {raw}: {prev} then {v}");
            prev = v;
        }
        for raw in 29..=350 {
            assert!((shape_axis(-raw, DEADZONE, RESPONSE_EXP) + shape_axis(raw, DEADZONE, RESPONSE_EXP)).abs() < 1e-12);
        }
    }

    #[test]
    fn the_curve_is_gentler_than_linear_near_centre() {
        // Half deflection should give appreciably less than half output, which is
        // the whole point of the exponent.
        let half = shape_axis(175, DEADZONE, RESPONSE_EXP);
        assert!(half < 0.5, "half deflection gave {half}");
    }
    #[test]
    fn a_curve_of_one_is_linear_in_the_post_deadzone_range() {
        // Half of the travel that remains *after* the deadzone must give exactly half
        // output when the curve is 1.0 — that is what "linear" has to mean here, since
        // the deadzone has already eaten the first slice of the stick.
        // 0.2 is chosen so the midpoint lands on an exact count: the deadzone ends at 70
        // and half the remaining travel is 140, so half_raw is exactly 210. A deadzone
        // whose midpoint falls between counts (0.5 gives 262.5) fails this on rounding
        // alone, which says nothing about the curve.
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
}
