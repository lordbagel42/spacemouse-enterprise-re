//! The panel's content model: what to draw, independent of how it's drawn.

/// One button tile: the physical key it's bound to (a V3DK slot name), the label and icon
/// id to show, and whether it is currently pressed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slot {
    pub v3dk: String,
    pub label: String,
    pub icon: Option<String>,
    pub pressed: bool,
}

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

/// Everything the renderer needs to draw one frame.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PanelModel {
    pub info: InfoLine,
    pub slots: Vec<Slot>,
}

/// The tile grid's shape.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    pub cols: usize,
    pub rows: usize,
}

impl Layout {
    /// The twelve function keys: 6 columns by 2 rows.
    pub fn keys12() -> Layout {
        Layout { cols: 6, rows: 2 }
    }
}

/// The twelve function-key V3DK slot names, in display order.
pub const SLOTS_KEYS12: [&str; 12] = [
    "V3DK_1",
    "V3DK_2",
    "V3DK_3",
    "V3DK_4",
    "V3DK_5",
    "V3DK_6",
    "V3DK_7",
    "V3DK_8",
    "V3DK_9",
    "V3DK_10",
    "V3DK_11",
    "V3DK_12",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys12_is_twelve_slots_in_a_six_by_two_grid() {
        assert_eq!(SLOTS_KEYS12.len(), 12);
        let l = Layout::keys12();
        assert_eq!((l.cols, l.rows), (6, 2));
        assert_eq!(l.cols * l.rows, SLOTS_KEYS12.len());
    }
}
