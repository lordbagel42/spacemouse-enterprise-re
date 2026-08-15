use crate::input::buttons::{button_name, v3dk_index};

/// Highest HID Button usage carried by report 0x03's 31-bit map. Codes above this
/// in report 0x1C are keys with no representation in that map.
const MAX_MAPPED_USAGE: u16 = 31;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Event {
    Motion {
        x: i16,
        y: i16,
        z: i16,
        rx: i16,
        ry: i16,
        rz: i16,
    },
    Button {
        usage: u8,
        v3dk: u8,
        name: Option<&'static str>,
        pressed: bool,
    },
    ScanCode {
        code: u16,
        extended: bool,
    },
    Disconnected,
    Reconnected,
}

/// Turns raw hidraw reports into events. Stateful, because report 0x03 carries the
/// whole button map on every change and presses must be recovered by diffing.
#[derive(Debug, Default)]
pub struct Decoder {
    prev_buttons: u32,
    have_prev: bool,
}

impl Decoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Call after a reconnect: button state across the gap is unknowable.
    pub fn forget_button_state(&mut self) {
        self.prev_buttons = 0;
        self.have_prev = false;
    }

    pub fn decode(&mut self, buf: &[u8]) -> Vec<Event> {
        let mut out = Vec::new();
        if buf.is_empty() {
            return out;
        }
        match buf[0] {
            0x01 if buf.len() >= 13 => {
                let a: Vec<i16> = (0..6)
                    .map(|i| i16::from_le_bytes([buf[1 + i * 2], buf[2 + i * 2]]))
                    .collect();
                out.push(Event::Motion {
                    x: a[0],
                    y: a[1],
                    z: a[2],
                    rx: a[3],
                    ry: a[4],
                    rz: a[5],
                });
            }
            0x03 if buf.len() >= 5 => {
                let mask = u32::from_le_bytes([buf[1], buf[2], buf[3], buf[4]]);
                let changed = if self.have_prev {
                    mask ^ self.prev_buttons
                } else {
                    mask
                };
                for bit in 0..31u8 {
                    if changed & (1 << bit) == 0 {
                        continue;
                    }
                    let usage = bit + 1;
                    out.push(Event::Button {
                        usage,
                        v3dk: v3dk_index(usage),
                        name: button_name(usage),
                        pressed: mask & (1 << bit) != 0,
                    });
                }
                self.prev_buttons = mask;
                self.have_prev = true;
            }
            0x1c => {
                // Six 16-bit array slots, like keyboard rollover.
                for slot in 0..6 {
                    let lo = 1 + slot * 2;
                    if lo + 1 >= buf.len() {
                        break;
                    }
                    let code = u16::from_le_bytes([buf[lo], buf[lo + 1]]);
                    if code == 0 {
                        continue;
                    }
                    out.push(Event::ScanCode {
                        code,
                        extended: code > MAX_MAPPED_USAGE,
                    });
                }
            }
            _ => {}
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_the_six_motion_axes_from_a_real_capture() {
        // Capture from the protocol reference §2.1.
        let buf = [
            0x01, 0xf6, 0xff, 0x00, 0x00, 0x32, 0x00, 0xac, 0xff, 0xeb, 0x00, 0x13, 0x00,
        ];
        let events = Decoder::new().decode(&buf);
        assert_eq!(
            events,
            vec![Event::Motion {
                x: -10,
                y: 0,
                z: 50,
                rx: -84,
                ry: 235,
                rz: 19
            }]
        );
    }

    #[test]
    fn reports_button_presses_and_releases_by_diffing() {
        let mut d = Decoder::new();
        // usage 13 down: bit 12 of the 31-bit map.
        let down = d.decode(&[0x03, 0x00, 0x10, 0x00, 0x00]);
        assert_eq!(
            down,
            vec![Event::Button {
                usage: 13,
                v3dk: 26,
                name: Some("1"),
                pressed: true
            }]
        );

        let up = d.decode(&[0x03, 0x00, 0x00, 0x00, 0x00]);
        assert_eq!(
            up,
            vec![Event::Button {
                usage: 13,
                v3dk: 26,
                name: Some("1"),
                pressed: false
            }]
        );
    }

    #[test]
    fn an_unchanged_button_map_produces_no_events() {
        let mut d = Decoder::new();
        d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]);
        assert!(d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]).is_empty());
    }

    #[test]
    fn forgetting_button_state_replays_the_same_mask_as_fresh_presses() {
        // Button state across a replug is unknowable, so forget_button_state() must
        // make the next report look like the first one ever seen — even if it
        // carries the exact same mask as before the gap. Otherwise the first press
        // after reconnection would get diffed away as "unchanged" and silently lost.
        let mut d = Decoder::new();
        let first = d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(
            first,
            vec![Event::Button {
                usage: 1,
                v3dk: v3dk_index(1),
                name: button_name(1),
                pressed: true
            }]
        );

        // Without forgetting, the identical mask would be diffed away to nothing.
        assert!(d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]).is_empty());

        d.forget_button_state();
        let after_reconnect = d.decode(&[0x03, 0x01, 0x00, 0x00, 0x00]);
        assert_eq!(
            after_reconnect,
            vec![Event::Button {
                usage: 1,
                v3dk: v3dk_index(1),
                name: button_name(1),
                pressed: true
            }]
        );
    }

    #[test]
    fn decodes_all_six_scan_code_rollover_slots() {
        // Report 0x1C is Input(Array), Report Size 16, Report Count 6 — six LE16
        // slots, not a single scalar in byte 1.
        let mut buf = [0u8; 13];
        buf[0] = 0x1c;
        buf[1] = 77; // extended key
        buf[3] = 13; // in-map key, second slot
        let events = Decoder::new().decode(&buf);
        assert_eq!(
            events,
            vec![
                Event::ScanCode {
                    code: 77,
                    extended: true
                },
                Event::ScanCode {
                    code: 13,
                    extended: false
                },
            ]
        );
    }

    #[test]
    fn empty_scan_code_slots_are_skipped() {
        let mut buf = [0u8; 13];
        buf[0] = 0x1c;
        assert!(Decoder::new().decode(&buf).is_empty());
    }

    #[test]
    fn v3dk_index_is_hid_usage_plus_thirteen() {
        assert_eq!(v3dk_index(1), 14); // MENU
        assert_eq!(v3dk_index(2), 15); // FIT
        assert_eq!(v3dk_index(23), 36); // ESC
        assert_eq!(v3dk_index(31), 44); // MINUS
    }

    #[test]
    fn names_the_confirmed_buttons() {
        assert_eq!(button_name(1), Some("MENU"));
        assert_eq!(button_name(2), Some("FIT"));
        assert_eq!(button_name(23), Some("ESC"));
        assert_eq!(button_name(26), Some("CTRL"));
        assert_eq!(button_name(0), None);
        assert_eq!(button_name(32), None);
    }
}
