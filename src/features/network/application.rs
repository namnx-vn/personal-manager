use super::{NetworkError, NetworkEvent};
use crate::core::cancellation::CancellationToken;
use std::sync::mpsc;

pub(crate) trait NetworkPort: Send + Sync {
    fn connect(
        &self,
        distro: &str,
        profile: &str,
        username: &str,
        password: &str,
        events: mpsc::Sender<NetworkEvent>,
    ) -> Result<(), NetworkError>;

    fn check(
        &self,
        distro: &str,
        events: mpsc::Sender<NetworkEvent>,
        cancellation: CancellationToken,
    );

    fn stop(&self, distro: &str, events: mpsc::Sender<NetworkEvent>);
}
