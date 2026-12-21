# Security rules

The canonical architecture and its process boundary are in [ARCHITECTURE.md](ARCHITECTURE.md). These security requirements preserve root `AGENTS.md`:

- Keep company profiles, embedded keys, passwords, auth files, internal URLs, and raw logs out of commits, fixtures, CI artifacts, and external services.
- Use Windows Credential Manager for credentials. Never pass passwords in process arguments or persist them in JSON. Zeroize temporary buffers and review error/crash cleanup.
- Treat selected OpenVPN profiles as executable input: OpenVPN runs as WSL root and profile hooks can execute code. Do not weaken TLS verification.
- Use structured executable arguments. Do not expose arbitrary shell execution in UI or IPC. Never kill unrelated processes or flush all firewall rules.
- Keep Tinyproxy loopback-only; do not change the Windows-wide proxy or host routes. Do not claim all Chrome traffic is captured, VPN protection, or a kill switch without evidence.
- Distinguish OpenVPN log state, local service/port checks, and actual end-to-end connectivity.
- Ask before live network/firewall changes, certificate installation, or behavior changes that affect routing. Respect company IT policy.

These rules apply to code, tests, documentation, CI and architecture fixtures.
