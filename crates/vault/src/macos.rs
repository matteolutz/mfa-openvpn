use security_framework::{
    access_control::{ProtectionMode, SecAccessControl},
    passwords::{
        AccessControlOptions, PasswordOptions, delete_generic_password_options, generic_password,
        set_generic_password_options,
    },
};

pub type PlatformError = security_framework::base::Error;

const SERVICE_NAME: &str = "de.matteolutz.mfa-openvpn";
const ERR_SEC_ITEM_NOT_FOUND: i32 = -25300;

#[derive(Default)]
pub struct MacOSVault {}

impl MacOSVault {
    fn keychain_options(&self, id: &str) -> PasswordOptions {
        let mut options = PasswordOptions::new_generic_password(SERVICE_NAME, id);

        options.use_protected_keychain();
        // don't synchronize passwords to other devices via iCloud Keychain
        options.set_access_synchronized(Some(false));

        options
    }

    fn delete_password(&self, id: &str) -> security_framework::base::Result<()> {
        let options = self.keychain_options(id);
        delete_generic_password_options(options)?;
        Ok(())
    }
}

impl crate::Vault for MacOSVault {
    fn store_password(&self, id: &str, password: &str) -> crate::Result<()> {
        println!("deleting password");

        match self.delete_password(id) {
            Ok(_) => {}
            // ignore "item not found" error, since we want to overwrite the password anyway
            Err(err) if err.code() == ERR_SEC_ITEM_NOT_FOUND => {}
            Err(err) => return Err(err.into()),
        }

        println!("password deleted");

        // Create the biometric access-control policy.
        let access_control = SecAccessControl::create_with_protection(
            Some(ProtectionMode::AccessibleWhenUnlockedThisDeviceOnly),
            AccessControlOptions::BIOMETRY_CURRENT_SET.bits(),
        )?;

        let mut options = self.keychain_options(id);
        options.set_access_control(access_control);

        set_generic_password_options(password.as_bytes(), options)?;

        Ok(())
    }

    fn retrieve_password(&self, id: &str) -> crate::Result<String> {
        let options = self.keychain_options(id);
        let password_bytes = generic_password(options)?;
        let password =
            String::from_utf8(password_bytes).map_err(crate::VaultError::FromUtf8Error)?;
        Ok(password)
    }
}
