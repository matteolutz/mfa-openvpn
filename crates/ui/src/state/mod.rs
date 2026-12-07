use std::{ops::Deref, sync::mpsc, thread::JoinHandle, time::Duration};

use gpui_kit::{App, AppContext, Entity, EventEmitter, Global, Task};

use crate::Profile;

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
    thread: Option<JoinHandle<()>>,
}

impl OpenVPNClient {
    pub fn new(client: openvpn::StatefulClient) -> Self {
        Self {
            client,
            thread: None,
        }
    }

    pub fn state(&self) -> openvpn::State {
        self.client.state()
    }

    pub fn is_running(&self) -> bool {
        self.thread.is_some()
    }

    pub fn load(&self, config: &openvpn::Config) -> openvpn::Result<openvpn::Evaluation> {
        let eval = self.client.evaluate(config)?;
        Ok(eval)
    }

    pub fn start(&mut self) {
        if self.thread.is_some() {
            // silently fail here
            println!("Tried to start the OpenVPNClient again. Please only call .start() once");
            return;
        }

        let client = self.client.clone();
        let join_handle = std::thread::spawn(move || {
            _ = client
                .connect()
                .inspect_err(|err| println!("OpenVPN client exited with error: {:?}", err));
        });
        self.thread = Some(join_handle);
    }

    pub fn stop(&mut self) {
        let Some(join_handle) = self.thread.take() else {
            println!(
                "Tried to stop the OpenVPNClient but it was not running. Please only call .stop() after .start()"
            );
            return;
        };

        self.client.stop();

        _ = join_handle
            .join()
            .inspect_err(|err| println!("OpenVPN thread panicked with: {:?}", err));
    }
}

impl EventEmitter<openvpn::Event> for OpenVPNClient {}

pub fn init(cx: &mut App) {
    let ui_state = UiState::new(cx);
    cx.set_global(ui_state);
}

pub struct SelectedProfile {
    evaluation: openvpn::Evaluation,
    profile: Profile,
}

impl Deref for SelectedProfile {
    type Target = Profile;

    fn deref(&self) -> &Self::Target {
        &self.profile
    }
}

/// Global UI state
///
/// This can be accessed via `cx.ui_state()` through
/// `UiStateGlobalExt`
pub struct UiState {
    client: Entity<OpenVPNClient>,
    current_profile: Entity<Option<SelectedProfile>>,

    vault: Box<dyn vault::Vault>,

    _event_task: Task<()>,
}

impl Global for UiState {}

impl UiState {
    pub fn new(cx: &mut App) -> Self {
        let (tx, rx) = mpsc::channel();
        let event_handler = OpenVPNEventHandler::new(tx);

        let client =
            openvpn::StatefulClient::new(event_handler).expect("Failed to build OpenVPN Client");

        let client_entity = cx.new(|_| OpenVPNClient::new(client));

        let _event_task = cx.spawn({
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

        let current_profile = cx.new(|_| None);

        Self {
            client: client_entity,
            current_profile,
            vault: vault::new_vault(),
            _event_task,
        }
    }
}

impl UiState {
    pub fn vault(&self) -> &dyn vault::Vault {
        self.vault.as_ref()
    }

    pub fn client(cx: &App) -> Entity<OpenVPNClient> {
        cx.global::<Self>().client.clone()
    }

    pub fn client_state(&self, cx: &App) -> openvpn::State {
        self.client.read(cx).client.state()
    }

    pub fn current_profile(cx: &App) -> Entity<Option<SelectedProfile>> {
        cx.global::<Self>().current_profile.clone()
    }
}

impl UiState {
    pub fn load_profile(profile: &Profile, cx: &mut App) {
        let Some(config) = profile.config() else {
            // TODO: error reporting
            return;
        };

        let Ok(evaluation) = Self::client(cx).read(cx).load(config) else {
            // TODO: error reporting
            return;
        };

        let profile = profile.clone();
        Self::current_profile(cx).update(cx, |p, cx| {
            *p = Some(SelectedProfile {
                evaluation,
                profile,
            });
            cx.notify();
        });
    }
}
