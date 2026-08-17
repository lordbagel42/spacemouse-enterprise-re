/// Every failure `nlserver` can produce.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("device: {0}")]
    Device(String),
    #[error("protocol: {0}")]
    Protocol(String),
    #[error("certificate: {0}")]
    Cert(String),
    #[error("trust store: {0}")]
    TrustStore(String),
}

pub type Result<T> = std::result::Result<T, Error>;
