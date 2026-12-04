#[derive(Debug)]
pub enum VaultError<P: std::fmt::Debug> {
    PlatformError(P),
    FromUtf8Error(std::string::FromUtf8Error),
}

impl<P: std::error::Error> From<P> for VaultError<P> {
    fn from(err: P) -> Self {
        Self::PlatformError(err)
    }
}
