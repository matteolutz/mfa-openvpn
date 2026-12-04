cfg_select! {
    all(target_os = "macos", feature = "macos-signed") => {
        mod macos;
        use crate::macos::PlatformError;
    }
    _ => {
        mod keyring;
        use crate::keyring::PlatformError;
    }
}

mod error;
pub use error::*;

pub type Result<T> = std::result::Result<T, VaultError<PlatformError>>;

pub trait Vault {
    fn store_password(&self, id: &str, password: &str) -> Result<()>;
    fn retrieve_password(&self, id: &str) -> Result<String>;
}

pub fn new_vault() -> Box<dyn Vault> {
    cfg_select! {
        all(target_os = "macos", feature = "macos-signed") => Box::new(macos::MacOSVault::default()),
        _ => Box::new(keyring::KeyringVault::default()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_store_and_retrieve() {
        let vault = new_vault();

        let id = "test_id";
        let password = "test_password";

        // store the password
        vault
            .store_password(id, password)
            .expect("Failed to store password");

        // retrieve the password
        let retrieved_password = vault
            .retrieve_password(id)
            .expect("Failed to retrieve password");

        assert_eq!(password, retrieved_password);
    }

    #[test]
    fn test_store_and_retreive_wrong_id() {
        let vault = new_vault();

        let store_id = "test_id";
        let retreive_id = "wrong_id";
        let password = "test_password";

        // store the password
        vault
            .store_password(store_id, password)
            .expect("Failed to store password");

        // retrieve the password
        let retreive_result = vault.retrieve_password(retreive_id);

        assert!(retreive_result.is_err());
    }
}
