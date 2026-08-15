//! Driver for the 3Dconnexion SpaceMouse Enterprise (`256f:c633`).
//!
//! Protocol reference: `SpaceMouse-Enterprise-Protocol.md` in the repository root.

pub mod display;
pub mod error;

pub use display::{Framebuffer, PANEL_FB, PANEL_H, PANEL_W};
pub use error::{Error, Result};
