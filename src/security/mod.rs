use zeroize::Zeroize;

pub(crate) trait CredentialPort: Send + Sync {
    fn save_password(&self, password: &mut String) -> Result<(), String>;
    fn get_password(&self) -> Result<String, String>;
    fn delete_password(&self) -> Result<(), String>;
}

#[derive(Default)]
pub(crate) struct WindowsCredentialStore;

impl WindowsCredentialStore {
    fn entry() -> Result<keyring::Entry, String> {
        keyring::Entry::new("PersonalVPNManager", "vpn-password").map_err(|error| error.to_string())
    }
}

impl CredentialPort for WindowsCredentialStore {
    fn save_password(&self, password: &mut String) -> Result<(), String> {
        let result = Self::entry().and_then(|entry| {
            entry
                .set_password(password)
                .map_err(|error| error.to_string())
        });
        password.zeroize();
        result
    }

    fn get_password(&self) -> Result<String, String> {
        Self::entry()?
            .get_password()
            .map_err(|error| error.to_string())
    }

    fn delete_password(&self) -> Result<(), String> {
        Self::entry()?
            .delete_credential()
            .map_err(|error| error.to_string())
    }
}
