use std::{error::Error, fmt, io};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConnectionState {
    Disconnected,
    Connecting,
    Connected,
    Interrupted,
    Disconnecting,
}

impl ConnectionState {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Disconnected => "Disconnected",
            Self::Connecting => "Connecting",
            Self::Connected => "Connected (OpenVPN reported)",
            Self::Interrupted => "VPN interrupted / authentication failed",
            Self::Disconnecting => "Disconnecting",
        }
    }

    pub(crate) fn observe_log_line(&mut self, line: &str, stopping: bool) {
        if line.contains("Initialization Sequence Completed") && !stopping {
            *self = Self::Connected;
        }
        if line.contains("AUTH_FAILED")
            || line.contains("SIGUSR1")
            || line.contains("Inactivity timeout")
        {
            *self = Self::Interrupted;
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct NetworkHealth {
    pub(crate) tunnel: bool,
    pub(crate) tinyproxy: bool,
    pub(crate) windows_port: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum OutputStream {
    Stdout,
    Stderr,
}

#[derive(Debug)]
pub(crate) struct NetworkLogEntry {
    pub(crate) stream: OutputStream,
    pub(crate) message: String,
}

#[derive(Debug)]
pub(crate) enum NetworkEvent {
    Line(NetworkLogEntry),
    End(String),
    Stop(String),
    Health(NetworkHealth),
}

#[derive(Debug)]
pub(crate) enum NetworkError {
    Process(io::Error),
    MissingPipe(&'static str),
    CredentialInput(io::Error),
}

impl fmt::Display for NetworkError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Process(error) => write!(formatter, "WSL process could not start: {error}"),
            Self::MissingPipe(name) => write!(formatter, "WSL process {name} was not available"),
            Self::CredentialInput(error) => {
                write!(formatter, "Credentials could not be sent to WSL: {error}")
            }
        }
    }
}

impl Error for NetworkError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Process(error) | Self::CredentialInput(error) => Some(error),
            Self::MissingPipe(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ConnectionState;

    #[test]
    fn openvpn_completion_is_reported_as_connected() {
        let mut state = ConnectionState::Connecting;
        state.observe_log_line("Initialization Sequence Completed", false);
        assert_eq!(state, ConnectionState::Connected);
    }

    #[test]
    fn openvpn_auth_failure_is_reported_as_interrupted() {
        let mut state = ConnectionState::Connecting;
        state.observe_log_line("AUTH_FAILED", false);
        assert_eq!(state, ConnectionState::Interrupted);
    }

    #[test]
    fn connection_completion_does_not_override_disconnect() {
        let mut state = ConnectionState::Disconnecting;
        state.observe_log_line("Initialization Sequence Completed", true);
        assert_eq!(state, ConnectionState::Disconnecting);
    }
}
