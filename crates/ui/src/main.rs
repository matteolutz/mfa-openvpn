use gpui_kit::{
    App, AppContext, Global, MenuItem, ParentElement, QuitMode, Render, Styled, WindowBounds,
    WindowOptions, application, div, open_window, px, size,
};
use gpui_tray::Tray;

mod state;
pub(crate) use state::*;

mod actions {
    gpui_kit::actions!(mfa_openvpn, [OpenWindow, Quit]);
}

struct MainWindow;

impl Render for MainWindow {
    fn render(
        &mut self,
        _window: &mut gpui_kit::Window,
        cx: &mut gpui_kit::prelude::Context<Self>,
    ) -> impl gpui_kit::prelude::IntoElement {
        let openvpn_state = cx.ui_state().client_state(cx);

        div()
            .flex()
            .flex_col()
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .child(format!("{:#?}", openvpn_state))
    }
}

struct OpenVPNTray(Tray);
impl Global for OpenVPNTray {}

fn main() {
    application()
        .with_assets(gpui_kit::assets::Assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(|cx| {
            gpui_kit::init(cx);

            let ui_state = UiState::new(cx);
            cx.set_global(ui_state);

            init_actions(cx);

            let tray = Tray::builder()
                .icon(example_icon())
                .tooltip("MFA OpenVPN")
                .menu(build_menu)
                .build(cx)
                .expect("Failed to build tray");

            cx.set_global(OpenVPNTray(tray));
        });
}

pub fn init_actions(cx: &mut App) {
    cx.on_action(|_: &actions::Quit, cx| cx.quit());
    cx.on_action(|_: &actions::OpenWindow, cx| crate::open_openvpn_window(cx));
}

fn open_openvpn_window(cx: &mut App) {
    if let Some(window) = cx.windows().first().cloned() {
        cx.defer(move |cx| {
            let _ = window.update(cx, |_, window, _| window.activate_window());
        });
    } else {
        open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::centered(None, size(px(500.), px(800.)), cx)),
                ..Default::default()
            },
            cx,
            |_, cx| cx.new(|_| MainWindow),
        )
        .expect("Failed to open window");
    }
}

fn build_menu(_cx: &mut App) -> Vec<MenuItem> {
    vec![
        MenuItem::action("Open", actions::OpenWindow),
        MenuItem::separator(),
        MenuItem::action("Quit", actions::Quit),
    ]
}

fn example_icon() -> gpui_tray::Icon {
    const SIZE: u32 = 32;
    let mut rgba = vec![0_u8; (SIZE * SIZE * 4) as usize];

    for y in 0..SIZE {
        for x in 0..SIZE {
            let offset = ((y * SIZE + x) * 4) as usize;
            let dx = x as i32 - 15;
            let dy = y as i32 - 15;
            let inside_circle = dx * dx + dy * dy <= 14 * 14;
            let inside_t = (8..=23).contains(&x) && (8..=12).contains(&y)
                || (14..=17).contains(&x) && (8..=24).contains(&y);

            if inside_t {
                rgba[offset..offset + 4].copy_from_slice(&[255, 255, 255, 255]);
            } else if inside_circle {
                rgba[offset..offset + 4].copy_from_slice(&[45, 105, 220, 255]);
            }
        }
    }

    gpui_tray::Icon::from_rgba(rgba, SIZE, SIZE)
        .build()
        .expect("Failed to build icon")
}
