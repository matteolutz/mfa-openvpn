use std::ops::Deref;

use crate::Event;

pub trait EventHandler: Send + Sync + 'static {
    fn on_event(&self, event: Event);
}

pub struct BoxedEventHandler {
    inner: Box<dyn EventHandler>,
}

impl Deref for BoxedEventHandler {
    type Target = dyn EventHandler;

    fn deref(&self) -> &Self::Target {
        self.inner.as_ref()
    }
}

impl<E: EventHandler> From<E> for BoxedEventHandler {
    fn from(value: E) -> Self {
        Self {
            inner: Box::new(value),
        }
    }
}

impl openvpn_connect::EventHandler for BoxedEventHandler {
    fn event(&self, event: openvpn_connect::Event) {
        match event.try_into() {
            Ok(event) => self.inner.on_event(event),
            Err(err) => eprintln!("Error: {:?}", err),
        }
    }
}
