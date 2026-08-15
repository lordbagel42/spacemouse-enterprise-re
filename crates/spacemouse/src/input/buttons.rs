/// HID Button usage 1..=31 to 3Dconnexion's `V3DK_*` name.
///
/// The relationship `V3DK index = HID usage + 13` was confirmed at four independent
/// anchor points. It does **not** extend to the keys that appear only in report 0x1C.
const NAMES: [&str; 31] = [
    "MENU", "FIT", "TOP", "LEFT", "RIGHT", "FRONT", "BOTTOM", "BACK", "ROLL_CW", "ROLL_CCW",
    "ISO1", "ISO2", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "ESC", "ALT", "SHIFT",
    "CTRL", "ROTATE", "PAN_ZOOM", "DOM_AXIS", "PLUS", "MINUS",
];

pub fn v3dk_index(usage: u8) -> u8 {
    usage.saturating_add(13)
}

pub fn button_name(usage: u8) -> Option<&'static str> {
    if usage == 0 || usage as usize > NAMES.len() {
        return None;
    }
    Some(NAMES[usage as usize - 1])
}
