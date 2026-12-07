use std::{path::PathBuf, sync::OnceLock};

static SETTINGS_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn settings_dir() -> &'static PathBuf {
    SETTINGS_DIR.get_or_init(|| {
        let dir = cfg_select! {
            target_os = "windows" => dirs::config_dir().expect("Failed to get config dir").join("mfa-openvpn"),

            any(target_os = "linux", target_os = "freebsd") => {
                if let Ok(flatpak_xdg_config) = std::env::var("FLATPAK_XDG_CONFIG_HOME") {
                    flatpak_xdg_config.into()
                } else {
                    dirs::config_dir().expect("failed to determine XDG_CONFIG_HOME directory")
                }
                .join("mfa-openvpn")
            },

            _ => dirs::home_dir().expect("Failed to get home dir").join(".config").join("mfa-openvpn")
        };

        if !dir.exists() {
            std::fs::create_dir_all(&dir).expect("Failed to create config dir");
        }

        dir
    })
}
