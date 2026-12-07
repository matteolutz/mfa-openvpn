use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone)]
pub enum StoredProfileCreds {
    #[default]
    None,

    Username {
        username: String,
    },

    UsernamePassword {
        username: String,
        password: String,
    },
}

impl StoredProfileCreds {
    fn username(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Username { username } => Some(username),
            Self::UsernamePassword { username, .. } => Some(username),
        }
    }

    fn password(&self) -> Option<&str> {
        match self {
            Self::None => None,
            Self::Username { .. } => None,
            Self::UsernamePassword { password, .. } => Some(password),
        }
    }

    pub fn from_username_password(
        username: impl AsRef<str>,
        password: impl AsRef<str>,
    ) -> Option<Self> {
        let has_username = !username.as_ref().is_empty();
        let has_password = !password.as_ref().is_empty();

        if !has_username && !has_password {
            None
        } else if has_username && !has_password {
            Some(Self::Username {
                username: username.as_ref().to_string(),
            })
        } else if has_username && has_password {
            Some(Self::UsernamePassword {
                username: username.as_ref().to_string(),
                password: password.as_ref().to_string(),
            })
        } else {
            // don't allow password without username
            None
        }
    }
}

/// An OpenVPN profile file (.ovpn).
///
/// This will serialize/deserialize to the path of the profile file,
/// and will attempt to load the profiel file when deserializing.
///
/// If the profile file cannot be loaded, the profile will be marked
/// as invalid.
#[derive(Clone)]
pub struct Profile {
    pub(crate) path: PathBuf,
    profile: LoadedProfile,
}

impl Profile {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let profile = LoadedProfile::try_load(&path)
            .unwrap_or_else(|err| LoadedProfile::Invalid(err.to_string()));
        Self { path, profile }
    }

    pub fn name(&self) -> String {
        match &self.profile {
            LoadedProfile::Invalid(_) => self
                .path
                .file_name()
                .map(|f| f.display().to_string())
                .unwrap_or_else(|| "<unknown>".to_string()),
            LoadedProfile::Valid { remote_name, .. } => remote_name.clone().unwrap_or_else(|| {
                self.path
                    .file_name()
                    .map(|f| f.display().to_string())
                    .unwrap_or_else(|| "<unknown>".to_string())
            }),
        }
    }

    pub fn is_valid(&self) -> bool {
        matches!(self.profile, LoadedProfile::Valid { .. })
    }

    pub fn config(&self) -> Option<&openvpn::Config> {
        match &self.profile {
            LoadedProfile::Invalid(_) => None,
            LoadedProfile::Valid { config, .. } => Some(config),
        }
    }

    pub fn error(&self) -> Option<&str> {
        match &self.profile {
            LoadedProfile::Invalid(err) => Some(err),
            LoadedProfile::Valid { .. } => None,
        }
    }

    fn username_key(&self) -> String {
        format!("{}-username", self.path.display())
    }

    fn password_key(&self) -> String {
        format!("{}-password", self.path.display())
    }

    pub fn store_creds(&self, creds: StoredProfileCreds, vault: &dyn vault::Vault) {
        if let Some(username) = creds.username() {
            _ = vault.store_password(&self.username_key(), username);
        }

        if let Some(password) = creds.username() {
            _ = vault.store_password(&&self.password_key(), password);
        }
    }

    pub fn creds(&self, vault: &dyn vault::Vault) -> Option<StoredProfileCreds> {
        if !self.is_valid() {
            return None;
        }

        let Ok(username) = vault.retrieve_password(&self.username_key()) else {
            return None;
        };

        let Ok(password) = vault.retrieve_password(&self.password_key()) else {
            return Some(StoredProfileCreds::Username { username });
        };

        Some(StoredProfileCreds::UsernamePassword { username, password })
    }
}

impl Serialize for Profile {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.path.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for Profile {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let path = PathBuf::deserialize(deserializer)?;
        Ok(Self::new(path))
    }
}

#[derive(Clone)]
enum LoadedProfile {
    Valid {
        config: openvpn::Config,
        remote_name: Option<String>,
    },

    Invalid(String),
}

impl LoadedProfile {
    fn try_load(path: &PathBuf) -> std::io::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config = openvpn::Config::new(&content);

        let remote_name = config
            .content
            .lines()
            .find_map(|l| l.strip_prefix("remote "))
            .map(|s| s.to_string());

        Ok(Self::Valid {
            config,
            remote_name,
        })
    }
}
