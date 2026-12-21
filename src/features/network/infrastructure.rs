use super::{
    NetworkError, NetworkEvent, NetworkHealth, NetworkLogEntry, NetworkPort, OutputStream,
};
use crate::core::cancellation::CancellationToken;
use crate::platform::{process, wsl};
use std::{
    io::{BufRead, BufReader, Write},
    net::{SocketAddr, TcpStream},
    process::Stdio,
    sync::mpsc,
    sync::Arc,
    thread,
    time::Duration,
};
use zeroize::{Zeroize, Zeroizing};

const START: &str = include_str!("../../../start.sh");
const STOP: &str = include_str!("../../../stop.sh");
const PROBE_TIMEOUT: Duration = Duration::from_secs(8);

struct RedactionSecrets {
    username: String,
    profile: String,
}

fn redact_line(mut line: String, secrets: &RedactionSecrets) -> String {
    for secret in [secrets.username.as_str(), secrets.profile.as_str()] {
        if !secret.is_empty() {
            line = line.replace(secret, "[redacted]");
        }
    }
    line
}

#[derive(Default)]
pub(crate) struct WslNetworkService;

impl NetworkPort for WslNetworkService {
    fn connect(
        &self,
        distro: &str,
        profile: &str,
        username: &str,
        password: &str,
        events: mpsc::Sender<NetworkEvent>,
    ) -> Result<(), NetworkError> {
        let mut child = process::spawn(
            wsl::command(distro).args(["bash", "-c", START, "vpn-manager", profile]),
            Stdio::piped(),
            Stdio::piped(),
            Stdio::piped(),
        )
        .map_err(NetworkError::Process)?;

        let mut input = match child.take_stdin() {
            Some(input) => input,
            None => {
                let _ = child.terminate();
                return Err(NetworkError::MissingPipe("stdin"));
            }
        };
        let mut password = Zeroizing::new(password.to_owned());
        let sent = input
            .write_all(username.as_bytes())
            .and_then(|()| input.write_all(b"\n"))
            .and_then(|()| input.write_all(password.as_bytes()))
            .and_then(|()| input.write_all(b"\n"));
        password.zeroize();
        drop(input);
        if let Err(error) = sent {
            let _ = child.terminate();
            return Err(NetworkError::CredentialInput(error));
        }

        let stderr = match child.take_stderr() {
            Some(stderr) => stderr,
            None => {
                let _ = child.terminate();
                return Err(NetworkError::MissingPipe("stderr"));
            }
        };
        let stdout = match child.take_stdout() {
            Some(stdout) => stdout,
            None => {
                let _ = child.terminate();
                return Err(NetworkError::MissingPipe("stdout"));
            }
        };
        let secrets = Arc::new(RedactionSecrets {
            username: username.to_owned(),
            profile: profile.to_owned(),
        });
        let stderr_events = events.clone();
        let stderr_secrets = Arc::clone(&secrets);
        thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(Result::ok) {
                let _ = stderr_events.send(NetworkEvent::Line(NetworkLogEntry {
                    stream: OutputStream::Stderr,
                    message: redact_line(line, &stderr_secrets),
                }));
            }
        });
        thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(Result::ok) {
                let _ = events.send(NetworkEvent::Line(NetworkLogEntry {
                    stream: OutputStream::Stdout,
                    message: redact_line(line, &secrets),
                }));
            }
            let _ = events.send(NetworkEvent::End(format!("{:?}", child.wait())));
        });
        Ok(())
    }

    fn check(
        &self,
        distro: &str,
        events: mpsc::Sender<NetworkEvent>,
        cancellation: CancellationToken,
    ) {
        let distro = distro.to_owned();
        thread::spawn(move || {
            let output = process::run_output_with_timeout(
                wsl::command(&distro).args([
                    "bash",
                    "-c",
                    "ip -o addr show dev tun0 2>/dev/null | grep -q ' inet ' && echo TUN; service tinyproxy status >/dev/null 2>&1 && echo PROXY",
                ]),
                PROBE_TIMEOUT,
                &cancellation,
            );
            let stdout = output
                .ok()
                .filter(|output| output.status.success())
                .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
                .unwrap_or_default();
            let windows_port = TcpStream::connect_timeout(
                &SocketAddr::from(([127, 0, 0, 1], 8888)),
                Duration::from_secs(2),
            )
            .is_ok();
            let _ = events.send(NetworkEvent::Health(NetworkHealth {
                tunnel: stdout.lines().any(|line| line.trim() == "TUN"),
                tinyproxy: stdout.lines().any(|line| line.trim() == "PROXY"),
                windows_port,
            }));
        });
    }

    fn stop(&self, distro: &str, events: mpsc::Sender<NetworkEvent>) {
        let distro = distro.to_owned();
        thread::spawn(move || {
            let result = process::run_output_with_timeout(
                wsl::command(&distro).args(["bash", "-c", STOP]),
                PROBE_TIMEOUT,
                &CancellationToken::default(),
            );
            let message = match result {
                Ok(output) if output.status.success() => "Stop requested".into(),
                Ok(output) => format!("Stop failed: {}", String::from_utf8_lossy(&output.stderr)),
                Err(error) => error.to_string(),
            };
            let _ = events.send(NetworkEvent::Stop(message));
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{redact_line, RedactionSecrets};

    #[test]
    fn logs_redact_credentials_and_profile_paths() {
        let secrets = RedactionSecrets {
            username: "test-user".into(),
            profile: "/home/test/company.ovpn".into(),
        };
        let line = redact_line(
            "user=test-user profile=/home/test/company.ovpn".into(),
            &secrets,
        );
        assert!(!line.contains("test-user"));
        assert!(!line.contains("company.ovpn"));
        assert_eq!(line.matches("[redacted]").count(), 2);
    }

    #[test]
    fn bundled_start_script_is_available() {
        assert!(super::START.contains("openvpn"));
        assert!(super::STOP.contains("openvpn"));
    }
}
