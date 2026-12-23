use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Config {
    pub(crate) distro: String,
    pub(crate) profile: String,
    pub(crate) username: String,
    pub(crate) auto: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            distro: "Ubuntu-24.04".into(),
            profile: "/home/REPLACE_ME/vpn/company.ovpn".into(),
            username: String::new(),
            auto: false,
        }
    }
}

pub(crate) trait SettingsPort: Send + Sync {
    fn load(&self) -> Config;
    fn save(&self, config: &Config) -> Result<(), String>;
}

#[derive(Default)]
pub(crate) struct JsonSettingsStore;

impl JsonSettingsStore {
    fn path() -> PathBuf {
        PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_else(|| ".".into()))
            .join("PersonalVPNManager")
            .join("config.json")
    }
}

impl SettingsPort for JsonSettingsStore {
    fn load(&self) -> Config {
        std::fs::read(Self::path())
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Config>(&bytes).ok())
            .unwrap_or_default()
    }

    fn save(&self, config: &Config) -> Result<(), String> {
        let path = Self::path();
        let parent = path
            .parent()
            .ok_or_else(|| "Settings path has no parent directory".to_owned())?;
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let bytes = serde_json::to_vec_pretty(config).map_err(|error| error.to_string())?;
        std::fs::write(path, bytes).map_err(|error| error.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn config_serialization_does_not_contain_a_password_field() {
        let serialized = serde_json::to_string(&Config::default()).unwrap();
        assert!(serialized.contains("\"distro\""));
        assert!(!serialized.contains("password"));
    }

    #[test]
    fn config_defaults_preserve_existing_profile_settings() {
        let config = Config::default();
        assert_eq!(config.distro, "Ubuntu-24.04");
        assert_eq!(config.profile, "/home/REPLACE_ME/vpn/company.ovpn");
        assert!(!config.auto);
    }
}
