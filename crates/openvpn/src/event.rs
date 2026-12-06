#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Connected,
}

impl TryFrom<openvpn_connect::Event> for Event {
    type Error = crate::Error;

    fn try_from(value: openvpn_connect::Event) -> Result<Self, Self::Error> {
        match value.name.as_str() {
            "CONNECTED" => Ok(Event::Connected),
            _ => Err(crate::Error::UnknownEvent(value)),
        }
    }
}
