use gpui_kit::{App, Global, MenuItem, Subscription};
use gpui_tray::Tray;

use crate::UiState;

pub fn init(cx: &mut App) {
    let tray = OpenVPNTray::new(cx);
    cx.set_global(tray);
}

pub struct OpenVPNTray {
    _tray: Tray,
    _subs: Vec<Subscription>,
}

impl Global for OpenVPNTray {}

impl OpenVPNTray {
    fn new(cx: &mut App) -> Self {
        let tray = Tray::builder()
            .icon(example_icon())
            .tooltip("MFA OpenVPN")
            .menu(build_menu)
            .build(cx)
            .expect("Failed to build tray");

        let _subs = vec![cx.observe_global::<UiState>(|_| {
            // update icon depending on the connection state
        })];

        Self { _tray: tray, _subs }
    }
}

fn build_menu(_cx: &mut App) -> Vec<MenuItem> {
    vec![
        MenuItem::action("Open", crate::actions::OpenWindow),
        MenuItem::separator(),
        MenuItem::action("Quit", crate::actions::Quit),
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
