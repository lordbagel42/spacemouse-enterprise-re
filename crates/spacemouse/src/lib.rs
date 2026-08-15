//! Driver for the 3Dconnexion SpaceMouse Enterprise (`256f:c633`).
//!
//! Protocol reference: `SpaceMouse-Enterprise-Protocol.md` in the repository root.

pub mod config;
pub mod display;
pub mod error;
pub mod hid;
pub mod input;
#[cfg(feature = "raw-reports")]
pub mod raw;

pub use config::Config;
pub use display::{Framebuffer, PANEL_FB, PANEL_H, PANEL_W};
pub use error::{Error, Result};
pub use hid::{HidRawDevice, HidTransport};
pub use input::{Decoder, Event};
