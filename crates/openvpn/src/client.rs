use std::{ops::Deref, sync::Arc};

use parking_lot::Mutex;

use crate::BoxedEventHandler;

#[derive(Debug, Default, Clone)]
pub enum State {
    #[default]
    Disconnected,

    Connected,
}

impl State {
    pub fn is_connected(&self) -> bool {
        matches!(self, State::Connected)
    }
}

struct StatefulEventHandler {
    inner: BoxedEventHandler,
    state: Arc<Mutex<State>>,
}

impl StatefulEventHandler {
    pub fn new(handler: impl crate::EventHandler, state: Arc<Mutex<State>>) -> Self {
        Self {
            inner: handler.into(),
            state,
        }
    }
}

impl crate::EventHandler for StatefulEventHandler {
    fn on_event(&self, event: crate::Event) {
        match &event {
            crate::Event::Connected => {
                let mut state = self.state.lock();
                *state = State::Connected;
            }
        }

        self.inner.on_event(event);
    }
}

pub struct StatefulClient {
    client: openvpn_connect::Client,
    state: Arc<Mutex<State>>,
}

impl StatefulClient {
    pub fn new(handler: impl crate::EventHandler) -> crate::Result<Self> {
        let state = Arc::new(Mutex::new(State::default()));
        let handler: BoxedEventHandler = StatefulEventHandler::new(handler, state.clone()).into();
        let client = openvpn_connect::Client::new(handler)?;

        Ok(Self { client, state })
    }

    pub fn state(&self) -> State {
        self.state.lock().clone()
    }
}

impl Deref for StatefulClient {
    type Target = openvpn_connect::Client;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}
