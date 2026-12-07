use gpui_kit::{
    AppContext, Context, Entity, InteractiveElement, ParentElement, Render, Styled, Window,
    base::v_flex, component::ActiveTheme, div, prelude::FluentBuilder,
};

use crate::{UiState, components::ProfileSelector};

pub struct MainWindow {
    profile_selector: Entity<ProfileSelector>,
}

impl MainWindow {
    pub fn new(_window: &mut Window, cx: &mut Context<Self>) -> Self {
        let profile_selector = cx.new(|cx| ProfileSelector::new(_window, cx));

        Self { profile_selector }
    }
}

impl Render for MainWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let current_profile = UiState::current_profile(cx).read(cx);

        v_flex()
            .p_4()
            .size_full()
            .relative()
            .justify_center()
            .items_center()
            .child(
                div()
                    .absolute()
                    .top_2()
                    .left_2()
                    .right_2()
                    .h_20()
                    .p_4()
                    .rounded_md()
                    .flex()
                    .justify_center()
                    .items_center()
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().background)
                    .shadow_md()
                    .child(self.profile_selector.clone()),
            )
            .child(div().rounded_full().size_64().when_else(
                current_profile.is_some(),
                |this| {
                    this.bg(cx.theme().success)
                        .text_color(cx.theme().success_foreground)
                        .text_center()
                        .child(current_profile.as_ref().unwrap().name())
                },
                |this| {
                    this.border_1()
                        .border_color(cx.theme().border)
                        .text_color(cx.theme().muted_foreground)
                },
            ))
    }
}
