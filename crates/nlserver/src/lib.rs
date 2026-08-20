//! A local reimplementation of 3Dconnexion's 3DxNLServer, so that an unmodified
//! browser on `cad.onshape.com` can drive the view from a SpaceMouse Enterprise.
//!
//! Protocol reference: `Onshape-3DxWare-Protocol.md` in the repository root.

pub mod bindings;
pub mod catalogue;
pub mod cert;
pub mod defaults;
pub mod device;
pub mod discovery;
pub mod error;
pub mod listen;
pub mod nav;
pub mod objects;
pub mod panel;
pub mod protolog;
pub mod reverse;
pub mod focus;
pub mod profiles;
pub mod session;
pub mod shaping;
pub mod spnav;
pub mod uinput;
pub mod wamp;

pub use error::{Error, Result};

/// The loopback address 3DxWare uses. The last three octets are ASCII '3', 'D', 'x'.
pub const NL_ADDR: [u8; 4] = [127, 51, 68, 120];
/// Dotted form, needed wherever an address is spelled as text.
pub const NL_ADDR_STR: &str = "127.51.68.120";
/// The well-known discovery port. Fixed: the client asks here first.
pub const DISCOVERY_PORT: u16 = 8181;
/// Default WebSocket port. Configurable; discovery advertises whatever is configured.
pub const DEFAULT_WS_PORT: u16 = 8182;
