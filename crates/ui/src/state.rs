use std::{ops::Deref, sync::mpsc, time::Duration};

use gpui_kit::{App, AppContext, Entity, EventEmitter, Global, Task};

/// Event Handler for the OpenVPN client
/// that just pipes all received events into
/// a mpsc channel
struct OpenVPNEventHandler {
    tx: mpsc::Sender<openvpn::Event>,
}

impl OpenVPNEventHandler {
    pub fn new(tx: mpsc::Sender<openvpn::Event>) -> Self {
        Self { tx }
    }
}

impl openvpn::EventHandler for OpenVPNEventHandler {
    fn on_event(&self, event: openvpn::Event) {
        _ = self.tx.send(event);
    }
}

/// Wrapper type for an `openvpn::StatefulClient'
/// so that we can implement `EventEmitter` on it
pub struct OpenVPNClient {
    client: openvpn::StatefulClient,
}

impl Deref for OpenVPNClient {
    type Target = openvpn::StatefulClient;

    fn deref(&self) -> &Self::Target {
        &self.client
    }
}

impl OpenVPNClient {
    pub fn new(client: openvpn::StatefulClient) -> Self {
        Self { client }
    }
}

impl EventEmitter<openvpn::Event> for OpenVPNClient {}

/// Global UI state
///
/// This can be accessed via `cx.ui_state()` through
/// `UiStateGlobalExt`
pub struct UiState {
    client: Entity<OpenVPNClient>,
    event_task: Task<()>,
}

impl Global for UiState {}

impl UiState {
    pub fn new(cx: &mut App) -> Self {
        let (tx, rx) = mpsc::channel();
        let event_handler = OpenVPNEventHandler::new(tx);

        let client =
            openvpn::StatefulClient::new(event_handler).expect("Failed to build OpenVPN Client");

        let client_entity = cx.new(|_| OpenVPNClient::new(client));

        let event_task = cx.spawn({
            let client = client_entity.clone();
            async move |cx| {
                loop {
                    let events = rx.try_iter().collect::<Vec<_>>();
                    if !events.is_empty() {
                        client.update(cx, |_, cx| {
                            for event in events {
                                cx.emit(event);
                            }

                            cx.notify();
                        });
                    }

                    cx.background_executor()
                        .timer(Duration::from_millis(16))
                        .await;
                }
            }
        });

        Self {
            client: client_entity,
            event_task,
        }
    }
}

impl UiState {
    pub fn client<'a>(&'a self, cx: &'a App) -> &'a OpenVPNClient {
        self.client.read(cx)
    }

    pub fn client_state(&self, cx: &App) -> openvpn::State {
        self.client.read(cx).client.state()
    }
}

pub trait UiStateGlobalExt {
    fn ui_state(&self) -> &UiState;
}

impl UiStateGlobalExt for App {
    fn ui_state(&self) -> &UiState {
        self.global()
    }
}
