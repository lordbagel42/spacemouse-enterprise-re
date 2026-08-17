//! Renders the SpaceMouse Enterprise's 640x150 LCD.
//!
//! Pure: no USB, no device, no deflate. Produces RGB24 that
//! `spacemouse::Framebuffer::from_rgb24` accepts directly. The daemon and the
//! `smconf` configurator share this crate, so the configurator's preview is the
//! same pixels the panel receives rather than a separate drawing that can drift.

pub mod icons;
pub mod model;
pub mod render;
pub mod theme;

pub use icons::IconStore;
pub use render::{render, Rgb24Frame};
pub use model::{InfoLine, Layout, PanelModel, Slot, SLOTS_KEYS12};
pub use theme::{parse_argb, IconMode, Rgba, TextSize, Theme, ThemeError};

/// Re-exported so nothing downstream hardcodes the panel geometry.
pub use spacemouse::display::{PANEL_H, PANEL_W};

/// Bytes in one RGB24 frame.
pub const RGB24_LEN: usize = PANEL_W * PANEL_H * 3;
