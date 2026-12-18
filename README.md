# Personal VPN Manager (Rust / Windows)
MVP source, not a compiled installer. Requires Windows 10/11, WSL2 Ubuntu-24.04, OpenVPN and Tinyproxy. Use only a trusted company VPN profile; the app runs OpenVPN as WSL root. Do not use concurrently with manually launched VPN or a shared Tinyproxy service.

## Setup
1. Disconnect Windows OpenVPN Connect and stop any manually started WSL OpenVPN (Ctrl+C in its terminal).
2. In Ubuntu: `sudo apt update && sudo apt install -y openvpn tinyproxy util-linux`. Configure Tinyproxy with Port 8888, Listen 127.0.0.1, Allow 127.0.0.1. Disable any automatic Tinyproxy startup if this instance is dedicated to the app.
3. In Ubuntu run `realpath ~/vpn/company.ovpn` and copy the output. The existing profile must already be copied into WSL. No VPN profile or secrets are bundled.
4. On Windows install Rust stable MSVC from https://rustup.rs and Visual Studio Build Tools with Desktop development with C++ and Windows SDK. In PowerShell in this source directory run `cargo build --release`. Run `target\release\personal-manager.exe`.
5. Enter distro, Linux profile path, username and password. Enable auto connect on app launch if desired. Save settings and Connect. Password uses Windows Credential Manager through keyring. Config JSON under LOCALAPPDATA contains only non-password settings. Credentials are transmitted over stdin and held temporarily in a root-only file under /run until VPN exits; abnormal termination can leave that file until WSL shutdown. No passwords should be put in command-line arguments.
6. FoxyProxy HTTP 127.0.0.1 port 8888. Verify `Test-NetConnection 127.0.0.1 -Port 8888` in PowerShell, then test internal site. Disconnect before closing app. If needed reopen app and use Disconnect to stop managed VPN. App does not adopt status of a pre-existing VPN process.
7. Optional Windows startup: Win+R, `shell:startup`, create a shortcut to the built exe. Enable auto connect in app first. Remove shortcut to disable.

## Limitations / verification
No Rust toolchain or Windows runtime was available during authoring; build and integration tests NOT RUN. Bash syntax checked only. No file picker, tray icon, reconnect policy, MFA flow, or kill switch. Profile path entered manually. Status reflects OpenVPN logs, not a network health probe. Tinyproxy starts before tunnel readiness; traffic can escape via normal WSL routes during connection/reconnect or split tunnel. Do not treat this as a fail-closed security boundary. Closing app is not a guaranteed disconnect; use Disconnect first. Auto-connect is opt-in. Check company policy before storing VPN credentials. Never publish the VPN profile or logs.

## v0.1.1
In-app health checks every 3 seconds while managed VPN runs: tun0 IPv4, Tinyproxy service, Windows TCP port 8888. Internal network is not tested. Windows build and runtime not verified. No kill switch.
