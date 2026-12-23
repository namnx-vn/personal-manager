use super::App;
use crate::{
    features::{
        browser::ChromeDevLauncher, network::WslNetworkService, projects::ProjectsFolderOpener,
    },
    security::WindowsCredentialStore,
    settings::JsonSettingsStore,
};
use std::sync::Arc;

pub(crate) fn create_app() -> App {
    App::new(
        Arc::new(JsonSettingsStore),
        Arc::new(WindowsCredentialStore),
        Arc::new(WslNetworkService),
        Box::new(ChromeDevLauncher),
        Box::new(ProjectsFolderOpener),
    )
}
