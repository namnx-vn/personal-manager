# Network feature

This feature owns the current managed OpenVPN session and local proxy diagnostics. Its application port is implemented by `WslNetworkService`; connection state and health values live in `domain.rs`.

The managed service runs through `wsl.exe` as root and consumes the bundled `start.sh` / `stop.sh`. It uses credentials from the injected credential port over stdin. Do not pass passwords in command-line arguments or add real profiles/logs to fixtures.

Health checks cover tun0 IPv4, Tinyproxy service status, and Windows loopback TCP port 8888 only. They do not verify internal access, routing, DNS, or fail-closed behavior. Tinyproxy starts before tunnel readiness; no kill switch is implemented.

See the feature `AGENTS.md` and `docs/architecture/SECURITY_RULES.md` before changing process or network behavior.
