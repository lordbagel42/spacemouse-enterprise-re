use crate::error::{Error, Result};
use crate::hid::HidTransport;

pub const REPORT_BRIGHTNESS: u8 = 0x11;
pub const REPORT_BEHAVIOUR: u8 = 0x14;
pub const REPORT_UNKNOWN_15: u8 = 0x15;
pub const REPORT_IDENTITY: u8 = 0x08;
pub const REPORT_SENSOR_A: u8 = 0x09;
pub const REPORT_SENSOR_B: u8 = 0x0A;
pub const REPORT_LED_OUTPUT: u8 = 0x04;

pub struct Config<T: HidTransport> {
    transport: T,
}

impl<T: HidTransport> Config<T> {
    pub fn new(transport: T) -> Self {
        Self { transport }
    }

    /// Crate-internal only. This is the seam `raw::RawAccess` uses to reach the
    /// transport directly; it must never be `pub`, because a `pub` accessor here
    /// would let any external crate write arbitrary report IDs — including the
    /// four in [`crate::raw::WRITE_ONLY_UNKNOWN`] — with no feature flag and no
    /// [`RiskAcknowledged`](crate::raw::RiskAcknowledged) token in the way.
    ///
    /// Only ever called from this module's own tests and from `raw.rs`, and
    /// `raw.rs` only exists with `raw-reports` enabled, so without that feature
    /// (and outside `cfg(test)`) nothing in the crate calls this — hence the cfg.
    #[cfg(any(test, feature = "raw-reports"))]
    pub(crate) fn transport_mut(&mut self) -> &mut T {
        &mut self.transport
    }

    /// LCD brightness on a 0..=100 scale.
    pub fn set_brightness(&mut self, level: u8) -> Result<()> {
        if level > 100 {
            return Err(Error::Range {
                what: "brightness",
                got: level as u32,
                max: 100,
            });
        }
        self.transport.set_feature(&[REPORT_BRIGHTNESS, level])
    }

    /// Status LEDs. Bit 0 is usage 0x4B, bit 1 is usage 0x4C.
    pub fn set_led(&mut self, mask: u8) -> Result<()> {
        if mask > 0b11 {
            return Err(Error::Range {
                what: "led mask",
                got: mask as u32,
                max: 3,
            });
        }
        self.transport.write_output(&[REPORT_LED_OUTPUT, mask])
    }

    /// The three constant writes the vendor driver applies to this product ID at
    /// startup. On a host that has never run 3Dconnexion software, reports 0x14 and
    /// 0x15 read back as `00 00 00 00` and `af` beforehand, so this genuinely changes
    /// device state rather than re-asserting a default.
    pub fn apply_base_configuration(&mut self) -> Result<()> {
        self.transport.set_feature(&[REPORT_BRIGHTNESS, 0x64])?;
        self.transport
            .set_feature(&[REPORT_BEHAVIOUR, 0xfc, 0xff, 0x07, 0x1c])?;
        self.transport.set_feature(&[REPORT_UNKNOWN_15, 0x64])?;
        Ok(())
    }

    fn read7(&mut self, id: u8) -> Result<[u8; 7]> {
        let mut buf = [0u8; 8];
        self.transport.get_feature(id, &mut buf)?;
        let mut out = [0u8; 7];
        out.copy_from_slice(&buf[1..8]);
        Ok(out)
    }

    /// Static device identity. Reads `4b 00 01 07 b8 12 c5` on the reference unit.
    pub fn identity(&mut self) -> Result<[u8; 7]> {
        self.read7(REPORT_IDENTITY)
    }

    /// Live raw values from the six-DoF optical sensor. These change between reads
    /// with the cap untouched, so they are telemetry, not stored calibration.
    pub fn raw_sensors(&mut self) -> Result<([u8; 7], [u8; 7])> {
        Ok((self.read7(REPORT_SENSOR_A)?, self.read7(REPORT_SENSOR_B)?))
    }

    /// Access to unidentified and potentially destructive device registers.
    ///
    /// Deliberately unreachable from the rest of this type: obtaining a
    /// [`RiskAcknowledged`](crate::raw::RiskAcknowledged) requires naming the risk.
    #[cfg(feature = "raw-reports")]
    pub fn raw(&mut self, _ack: crate::raw::RiskAcknowledged) -> crate::raw::RawAccess<'_, T> {
        crate::raw::RawAccess { config: self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::MockHid;

    #[test]
    fn base_configuration_sends_the_three_documented_writes_in_order() {
        let mut c = Config::new(MockHid::new());
        c.apply_base_configuration().unwrap();
        assert_eq!(
            c.transport_mut().writes,
            vec![
                vec![0x11, 0x64],
                vec![0x14, 0xfc, 0xff, 0x07, 0x1c],
                vec![0x15, 0x64],
            ]
        );
    }

    #[test]
    fn brightness_is_a_two_byte_feature_report() {
        let mut c = Config::new(MockHid::new());
        c.set_brightness(50).unwrap();
        assert_eq!(c.transport_mut().writes, vec![vec![0x11, 50]]);
    }

    #[test]
    fn brightness_above_100_is_rejected_rather_than_clamped() {
        let mut c = Config::new(MockHid::new());
        let err = c.set_brightness(101).unwrap_err();
        assert!(matches!(
            err,
            Error::Range {
                what: "brightness",
                got: 101,
                max: 100
            }
        ));
        assert!(
            c.transport_mut().writes.is_empty(),
            "must not write on rejection"
        );
    }

    #[test]
    fn led_is_an_output_report_carrying_a_two_bit_mask() {
        // The descriptor declares two LED-page usages (0x4B, 0x4C) as 2 output bits.
        let mut c = Config::new(MockHid::new());
        c.set_led(0b11).unwrap();
        assert_eq!(c.transport_mut().outputs, vec![vec![0x04, 0x03]]);
    }

    #[test]
    fn led_mask_above_two_bits_is_rejected() {
        let mut c = Config::new(MockHid::new());
        assert!(matches!(
            c.set_led(4).unwrap_err(),
            Error::Range {
                what: "led mask",
                got: 4,
                max: 3
            }
        ));
    }

    #[test]
    fn raw_sensors_reads_the_two_distinct_report_ids() {
        // Canned per-ID responses, not real telemetry: on real hardware 0x09 and 0x0A
        // change between reads with the cap untouched, so asserting particular VALUES
        // here would be wrong. What this pins is the WIRING — that sensor A and sensor B
        // come from two DISTINCT report IDs (0x09 and 0x0A) rather than, say, a
        // copy-paste typo that reads 0x09 twice, which would go undetected without this.
        let mut hid = MockHid::new();
        hid.feature_responses.insert(REPORT_SENSOR_A, vec![0xAA; 7]);
        hid.feature_responses.insert(REPORT_SENSOR_B, vec![0xBB; 7]);
        let mut c = Config::new(hid);

        let (a, b) = c.raw_sensors().unwrap();

        assert_eq!(a, [0xAA; 7], "sensor A must come from report 0x09");
        assert_eq!(b, [0xBB; 7], "sensor B must come from report 0x0A");
        assert_ne!(a, b, "the two reads must hit distinct report IDs");
    }

    #[test]
    fn identity_returns_the_seven_data_bytes() {
        let mut hid = MockHid::new();
        hid.feature_responses
            .insert(0x08, vec![0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
        let mut c = Config::new(hid);
        assert_eq!(
            c.identity().unwrap(),
            [0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]
        );
    }
}
