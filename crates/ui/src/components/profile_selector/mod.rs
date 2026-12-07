use std::path::PathBuf;

use gpui_kit::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, PathPromptOptions, Render,
    SharedString, Styled, Subscription, Window,
    base::{Disableable, input::InputState, v_flex},
    component::{
        ActiveTheme, IconName, WindowExt,
        button::{Button, ButtonVariants},
        dialog::DialogEntrance,
        input::{Input, InputContentType},
        red_400,
        select::{SearchableVec, Select, SelectItem, SelectState},
    },
    div,
};

use crate::{GlobalSettings, Profile, SettingsGlobalExt, StoredProfileCreds, UiState};

#[derive(Clone)]
struct ProfileSelectItem {
    path: PathBuf,

    profile_name: SharedString,

    /// If the profile is invalid, this will contain the error message.
    /// If the profile is valid, this will be `None`
    error: Option<SharedString>,
}

impl SelectItem for ProfileSelectItem {
    type Value = PathBuf;

    fn title(&self) -> SharedString {
        self.profile_name.clone()
    }

    fn display_title(&self) -> Option<gpui_kit::AnyElement> {
        if let Some(err) = self.error.as_ref() {
            Some(
                div()
                    .child(self.profile_name.clone())
                    .child(err.clone())
                    .text_color(red_400())
                    .into_any_element(),
            )
        } else {
            None
        }
    }

    fn value(&self) -> &Self::Value {
        &self.path
    }
}

impl From<&Profile> for ProfileSelectItem {
    fn from(value: &Profile) -> Self {
        Self {
            path: value.path.clone(),
            profile_name: value.name().into(),
            error: value.error().map(|e| e.into()),
        }
    }
}

type Delegate = SearchableVec<ProfileSelectItem>;

pub struct ProfileSelector {
    select_state: Entity<SelectState<Delegate>>,

    _subs: Vec<Subscription>,
}

impl ProfileSelector {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let profiles = cx
            .settings()
            .profiles()
            .iter()
            .map(|p| p.into())
            .collect::<Vec<_>>();

        let select_state =
            cx.new(|cx| SelectState::new(SearchableVec::new(profiles), None, window, cx));

        let _subs = vec![
            cx.observe_global_in::<GlobalSettings>(window, |this, window, cx| {
                let profiles = cx
                    .settings()
                    .profiles()
                    .iter()
                    .map(|p| p.into())
                    .collect::<Vec<_>>();

                this.select_state.update(cx, |select_state, cx| {
                    select_state.set_items(SearchableVec::new(profiles), window, cx);
                })
            }),
            cx.observe(&select_state, |_, select_state, cx| {
                if let Some(profile) = select_state
                    .read(cx)
                    .selected_value()
                    .and_then(|path| cx.settings().profiles().iter().find(|p| &p.path == path))
                    .cloned()
                {
                    UiState::load_profile(&profile, cx);
                }
            }),
            // TODO: also handle the other way around
        ];

        Self {
            select_state,
            _subs,
        }
    }
}

impl ProfileSelector {
    fn register_profile(&mut self, profile: Profile, window: &mut Window, cx: &mut App) {
        let username = cx.new(|cx| InputState::new(window, cx).placeholder("Ask for username"));
        let password = cx.new(|cx| {
            InputState::new(window, cx)
                .masked(true)
                .placeholder("Ask for password")
        });

        window.open_dialog(cx, move |dialog, _, cx| {
            dialog
                .entrance(DialogEntrance::None)
                .title(format!("Add Profile {:?}", profile.name()))
                .child(
                    v_flex()
                        .py_4()
                        .gap_2()
                        .child(Input::new(&username))
                        .child(
                            Input::new(&password)
                                .content_type(InputContentType::Password)
                                .mask_toggle(),
                        )
                        .child(
                            Button::new("save-profile")
                                .label("Save")
                                .disabled(
                                    username.read(cx).value().is_empty()
                                        && !password.read(cx).value().is_empty(),
                                )
                                .on_click({
                                    let username = username.clone();
                                    let password = password.clone();
                                    let profile = profile.clone();

                                    move |_, _, cx| {
                                        let Some(creds) =
                                            StoredProfileCreds::from_username_password(
                                                username.read(cx).value(),
                                                password.read(cx).value(),
                                            )
                                        else {
                                            return;
                                        };

                                        let profile = profile.clone();
                                        profile.store_creds(creds, cx.global::<UiState>().vault());
                                        cx.update_settings(move |settings| {
                                            settings.add_profile(profile)
                                        });
                                    }
                                }),
                        ),
                )
        });
        // cx.update_settings(|settings| settings.add_profile(profile))
    }

    fn add_profile(this: Entity<Self>, window: &mut Window, cx: &mut App) {
        let paths_rx = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some("Select an OpenVPN Profile (.ovpn)".into()),
        });

        window
            .spawn(cx, async move |cx| {
                let Ok(Ok(Some(paths))) = paths_rx.await else {
                    return;
                };

                let Some(path) = paths.first() else {
                    return;
                };

                let profile = Profile::new(path);
                _ = cx.update(|window, cx| {
                    this.update(cx, |this, cx| {
                        Self::register_profile(this, profile, window, cx)
                    })
                });
            })
            .detach();
    }
}

impl Render for ProfileSelector {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        v_flex()
            .items_start()
            .w_full()
            .gap_1()
            .child(Select::new(&self.select_state).empty({
                let this = cx.entity();
                move |_, cx| {
                    v_flex()
                        .h_24()
                        .justify_center()
                        .items_center()
                        .text_color(cx.theme().muted_foreground)
                        .child("No profiles added")
                        .child(
                            Button::new("empty-add-profile")
                                .icon(IconName::Plus)
                                .label("Add Profile")
                                .on_click({
                                    let this = this.clone();
                                    move |_, window, cx| Self::add_profile(this.clone(), window, cx)
                                }),
                        )
                }
            }))
            .child(
                Button::new("add-profile")
                    .ml_2()
                    .text_sm()
                    .link()
                    .label("Add Profile")
                    .on_click({
                        let this = cx.entity();
                        move |_, window, cx| Self::add_profile(this.clone(), window, cx)
                    }),
            )
    }
}
