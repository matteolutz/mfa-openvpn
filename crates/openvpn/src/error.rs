#[derive(Debug)]
pub enum Error {
    UnknownEvent(openvpn_connect::Event),
    OpenVPNConnectError(openvpn_connect::Error),
}

impl From<openvpn_connect::Error> for Error {
    fn from(value: openvpn_connect::Error) -> Self {
        Error::OpenVPNConnectError(value)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
