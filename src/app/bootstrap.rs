use super::App;
use crate::{
    features::{browser::ChromeDevLauncher, network::WslNetworkService},
    security::WindowsCredentialStore,
    settings::JsonSettingsStore,
};

pub(crate) fn create_app() -> App {
    App::new(
        Box::new(JsonSettingsStore),
        Box::new(WindowsCredentialStore),
        Box::new(WslNetworkService),
        Box::new(ChromeDevLauncher),
    )
}
