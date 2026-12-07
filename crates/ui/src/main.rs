use gpui_kit::{
    App, AppContext, QuitMode, WindowBounds, WindowOptions, application, open_window, px, size,
};

mod state;
pub(crate) use state::*;

mod settings;
pub(crate) use settings::*;

mod windows;

mod tray;

mod actions;

mod components;

mod dirs;
pub use dirs::*;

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
            |window, cx| cx.new(|cx| windows::MainWindow::new(window, cx)),
        )
        .expect("Failed to open window");
    }
}

pub fn init_actions(cx: &mut App) {
    cx.on_action(|_: &actions::Quit, cx| cx.quit());
    cx.on_action(|_: &actions::OpenWindow, cx| crate::open_openvpn_window(cx));
}

fn main() {
    application()
        .with_assets(gpui_kit::assets::Assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(|cx| {
            gpui_kit::init(cx);

            settings::init(cx);
            state::init(cx);
            init_actions(cx);
            tray::init(cx);
        });
}
