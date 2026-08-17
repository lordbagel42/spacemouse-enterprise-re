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
pub fn shape_axis(raw: i16) -> f64 {
    let n = (raw as f64 / AXIS_FULL_SCALE).clamp(-1.0, 1.0);
    let a = n.abs();
    if a <= DEADZONE {
        return 0.0;
    }
    let t = (a - DEADZONE) / (1.0 - DEADZONE);
    n.signum() * t.powf(RESPONSE_EXP)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_is_dead() {
        assert_eq!(shape_axis(0), 0.0);
    }

    #[test]
    fn inside_the_deadzone_is_dead() {
        // 8% of 350 is 28 counts; 20 is comfortably inside.
        assert_eq!(shape_axis(20), 0.0);
        assert_eq!(shape_axis(-20), 0.0);
    }

    #[test]
    fn full_deflection_is_unity() {
        assert!((shape_axis(350) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-350) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn beyond_full_scale_clamps() {
        assert!((shape_axis(1400) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-1400) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn response_is_monotonic_and_sign_preserving() {
        let mut prev = 0.0;
        for raw in 29..=350 {
            let v = shape_axis(raw);
            assert!(v > 0.0, "raw {raw} gave {v}");
            assert!(v >= prev, "not monotonic at {raw}: {prev} then {v}");
            prev = v;
        }
        for raw in 29..=350 {
            assert!((shape_axis(-raw) + shape_axis(raw)).abs() < 1e-12);
        }
    }

    #[test]
    fn the_curve_is_gentler_than_linear_near_centre() {
        // Half deflection should give appreciably less than half output, which is
        // the whole point of the exponent.
        let half = shape_axis(175);
        assert!(half < 0.5, "half deflection gave {half}");
    }
}
