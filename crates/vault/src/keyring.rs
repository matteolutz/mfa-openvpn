pub type PlatformError = keyring::Error;

const SERVICE_NAME: &str = "de.matteolutz.mfa-openvpn";

#[derive(Default)]
pub struct KeyringVault {}

impl crate::Vault for KeyringVault {
    fn store_password(&self, id: &str, password: &str) -> crate::Result<()> {
        let entry = keyring::Entry::new(SERVICE_NAME, id)?;
        entry.set_password(password)?;
        Ok(())
    }

    fn retrieve_password(&self, id: &str) -> crate::Result<String> {
        let entry = keyring::Entry::new(SERVICE_NAME, id)?;
        let password = entry.get_password()?;
        Ok(password)
    }
}
