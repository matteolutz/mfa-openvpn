mod profile;
use std::{io, path::PathBuf};

use gpui_kit::{App, BorrowAppContext, Global};
pub use profile::*;

use serde::{Deserialize, Serialize};

use crate::settings_dir;

pub fn init(cx: &mut App) {
    let settings_file = settings_dir().join("settings.json");
    let settings = GlobalSettings::new(settings_file).expect("Failed to open/parse settings");
    cx.set_global(settings);
}

#[derive(Serialize, Deserialize, Default)]
pub struct Settings {
    profiles: Vec<Profile>,
}

impl Settings {
    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    pub fn add_profile(&mut self, profile: Profile) {
        self.profiles.push(profile);
    }
}

pub struct GlobalSettings {
    settings: Settings,
    file: PathBuf,
}

impl GlobalSettings {
    fn new(file: impl Into<PathBuf>) -> io::Result<Self> {
        let file = file.into();

        let settings = if file.exists() {
            let reader = std::fs::File::open(&file)?;
            serde_json::from_reader(reader)?
        } else {
            Settings::default()
        };

        Ok(Self { settings, file })
    }

    fn save(&self) -> std::io::Result<()> {
        let writer = std::fs::File::create(&self.file)?;
        serde_json::to_writer(writer, &self.settings)?;
        Ok(())
    }
}

impl Global for GlobalSettings {}

pub trait SettingsGlobalExt {
    fn settings(&self) -> &Settings;
    fn update_settings(&mut self, update: impl FnOnce(&mut Settings));
}

impl SettingsGlobalExt for App {
    fn settings(&self) -> &Settings {
        &self.global::<GlobalSettings>().settings
    }

    fn update_settings(&mut self, update: impl FnOnce(&mut Settings)) {
        self.update_global(|s: &mut GlobalSettings, _| {
            update(&mut s.settings);
            _ = s
                .save()
                .inspect_err(|err| println!("Failed to save settings: {}", err));
        });
    }
}
