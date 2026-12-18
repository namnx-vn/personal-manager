# Development context — 2026-12-18

## Confirmed user goals
Native personal Windows Rust app; automatically start OpenVPN, save credentials, auto-login, display connection status in app. Existing setup uses Ubuntu WSL2, OpenVPN, Tinyproxy and FoxyProxy so selected Chrome traffic can use company VPN without changing Windows-wide routing. No Docker. Firewall management discussed as future capability, not implemented or approved in detail.

## Environment and setup
Windows PowerShell, VS Code/Codex, Ubuntu-24.04 WSL2 (verify installed). Install openvpn and tinyproxy in Ubuntu if absent. Existing profile is copied by user into ~/vpn/company.ovpn; use `realpath ~/vpn/company.ovpn` in Ubuntu to obtain actual Linux path. Do not bundle original profile. Tinyproxy intended settings: Port 8888, Listen 127.0.0.1, Allow 127.0.0.1. FoxyProxy HTTP 127.0.0.1:8888, no proxy credentials. Actual service configuration, WSL forwarding, DNS and VPN connectivity NOT_VERIFIED. Disconnect competing manually started VPN before managed test. Profile uses TUN, UDP, username/password; do not reproduce embedded keys or endpoints.

## Source evidence (v0.1.1 ZIP)
- Cargo.toml: package personal-manager 0.1.1, edition 2021; eframe 0.31; keyring 3 windows-native; serde 1 derive, serde_json 1, zeroize 1.
- src/main.rs: Config {distro, profile, username, auto}; path() uses %LOCALAPPDATA%/PersonalVPNManager/config.json. entry() uses service PersonalVPNManager, account vpn-password. wsl() invokes wsl.exe -d DISTRO -u root --, hidden console on Windows.
- App::new loads config and optionally connects. App::save stores password via keyring and zeroizes input; JSON contains non-password fields. App::connect starts embedded start.sh via bash -c, sends credentials over stdin, reads stdout/stderr in threads. App::stop invokes embedded stop.sh. App::check polls tun0 IPv4, tinyproxy service and Windows TCP port 8888. Event enum: Line, End, Stop, Health. eframe::App::update handles events, 3-second health polling while busy, 500-line in-memory log, 250ms repaint. Connected state comes from OpenVPN Initialization Sequence Completed; AUTH_FAILED/SIGUSR1/Inactivity timeout set interruption state. Internal network explicitly not tested.
- start.sh: umask 077, /run/personal-manager, flock, temporary auth file, trap cleanup, starts tinyproxy BEFORE openvpn, stores PID, waits for child. Uses --auth-nocache --auth-retry none. Temporary credential remains until cleanup. stop.sh checks PID and /proc/PID/comm then sends TERM. No kill switch.
- README.md: setup and build instructions. No Cargo.lock or tests in archive.

## Current blocker
Observed user cargo build --release failed fetching https://index.crates.io/config.json: curl error 60, Schannel SEC_E_UNTRUSTED_ROOT (0x80090325). Not evidence of Rust compilation error. Cause not confirmed. Diagnose with curl.exe -v https://index.crates.io/config.json, proxy environment and Cargo config. Use verified IT CA or approved network; never disable certificate verification. Build and runtime remain NOT_RUN/NOT_VERIFIED. No EXE delivered.

## Known gaps / audit targets
- Proxy starts before tunnel readiness and may route directly when VPN fails; highest security gap. Stop cleanup also stops shared tinyproxy service; assess ownership and preserve unrelated services.
- Root WSL invocation and arbitrary profile directives are trust boundaries. Review privileged hooks, file ownership, auth temp file lifetime, stale files and PID reuse. Existing PID check only checks process name.
- Status is string-based; health probes can be stale or reflect unrelated tunnel/proxy. No session generation ID, probe timeout for WSL command, robust lifecycle/exit handling or end-to-end verification. App close behavior not verified. UI can report OpenVPN connected while proxy health fails.
- Password keyring is single account; multi-profile credential isolation not implemented. Config save atomicity and error handling need review.
- No file picker, tray, toast, reconnect policy, firewall UI, automated startup registration, installer, tests or Windows runtime evidence. Startup shortcut is manual. No proof of DNS leak prevention or browser bypass protection.

## Proposed roadmap (not an approved detailed implementation plan)
P0: inspect actual workspace/diff, diagnose Cargo TLS, compile baseline, record environment and real service state. Add safe test fixtures and gitignore.
P1: typed connection state machine (Disconnected, Connecting, Connected, Degraded, Reconnecting, Disconnecting, Error), session-scoped events, bounded health checks, clear errors, configurable internal URL check via proxy, distinguish tunnel/service/port/end-to-end. No external health endpoint by default without user approval.
P2: lifecycle and credential hardening, managed process ownership, crash recovery, trusted profile import/file picker, profile-specific credentials, safe cleanup, explicit disconnect behavior. No automatic retry on auth failure; respect MFA and company policy.
P3: scoped fail-closed firewall for managed proxy, inspect actual interface/routes/DNS and nftables support first. Design for VPN-only egress, local client responses, approved DNS, no impact to OpenVPN transport or unrelated WSL apps. Test VPN down/up/reconnect and rollback. No global firewall flush. Explicit approval before applying live rules.
P4: UX (tray, Windows notifications, startup opt-in, settings, logs redaction, optional domain filtering). Tinyproxy cannot inspect encrypted HTTPS contents. Validate filter syntax against installed version.
P5: packaging, release build, Windows manual acceptance, optional installer. No claims of portability without testing.

## Acceptance checks
- cargo fmt --check; cargo check; cargo clippy --all-targets -- -D warnings; cargo test; cargo build --release.
- Windows: wsl -l -v; Test-NetConnection 127.0.0.1 -Port 8888; Ubuntu: ip addr show tun0; service tinyproxy status; ss -lntp. Verify actual routing and internal website via configured proxy. A public IP comparison alone is insufficient for split tunnel.
- Test valid/invalid credentials, missing profile, unavailable WSL, duplicate connection, VPN drop, proxy failure, disconnect, app exit/restart, credential deletion, no secret logging. Test no direct fallback once kill switch implemented, including DNS and IPv6 as applicable. Verify unrelated Windows traffic unaffected.
- Current next action: P0 baseline build and audit. No live firewall changes yet.

## Update — 2026-12-18 Tinyproxy and WSL connection diagnosis
- `start.sh` now restarts Tinyproxy before launching OpenVPN so edited Tinyproxy settings are loaded on app-managed connect. This assumes Tinyproxy is dedicated to this app; restart and cleanup can interrupt other clients.
- User-provided manual WSL output reached `Initialization Sequence Completed`; read-only checks found an OpenVPN process and a `tun0` IPv4 address. The app does not adopt manually launched sessions, so its UI can still say Disconnected.
- Root cause: `wsl()` used the `--` separator, which let WSL's default shell pre-process the `bash -c` script before Bash ran it. A Rust-to-WSL reproduction showed command substitutions and variable expansions becoming empty, leading `mktemp` to run before the directory existed and the credential redirection to use an empty path. `wsl()` now uses `--exec`; the script retains a random mode-600 auth file under the mode-700 `/run/personal-manager` directory.
- A synthetic Rust-to-WSL check using `--exec` confirmed username/password input arrives and the random mode-600 auth file is created correctly. `cargo build --target-dir .\target-rebuild -j 1` succeeded with the fix.
- No app-managed VPN connection was run by the agent because a manual OpenVPN session is active. Next: stop that session with Ctrl+C in its originating terminal, launch `target-rebuild\debug\personal-manager.exe`, and test one app-managed connection only if Tinyproxy is dedicated.
