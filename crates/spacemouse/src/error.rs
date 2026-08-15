use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    #[error("frame buffer must be {expected} bytes, got {got}")]
    FrameSize { expected: usize, got: usize },

    #[error("zlib deflate failed with code {0}")]
    Compress(i32),

    #[error("usb error: {0}")]
    Usb(String),

    #[error("hid error: {0}")]
    Hid(#[from] std::io::Error),

    #[error("SpaceMouse Enterprise (256f:c633) not found, or no permission to open it")]
    DeviceNotFound,

    #[error("{what} must be 0..={max}, got {got}")]
    Range {
        what: &'static str,
        got: u32,
        max: u32,
    },

    #[error("display may be desynced after a failed frame write; call reset() to re-enumerate the device")]
    Desynced,
}
