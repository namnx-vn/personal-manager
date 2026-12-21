# Network feature

## Purpose

Own managed VPN lifecycle, OpenVPN log interpretation, tunnel/Tinyproxy/loopback diagnostics, and network-specific events.

## Layers and interfaces

- `domain.rs` owns typed connection state and health values; keep it pure.
- `application.rs` owns the network port used by desktop orchestration.
- `infrastructure.rs` implements that port with WSL and platform facilities.
- Keep the public surface limited to the typed state, health, events, port, and production adapter.

## Dependencies

Domain must not depend on eframe, WSL, shell, filesystem, credentials, or concrete infrastructure. Infrastructure may depend on the feature port and `src/platform`. Network must not reach into Browser or app UI internals.

## Invariants and security

- WSL root execution and OpenVPN profiles are privileged trust boundaries; use trusted profiles only.
- Pass executable arguments structurally. Never expose arbitrary shell execution.
- Preserve loopback-only proxy behavior and distinguish OpenVPN log state and local checks from end-to-end connectivity.
- Do not implement a kill switch, Windows-wide proxy/route changes, global firewall flush, or certificate installation without separate approval and verification.
- Do not log or persist credentials, auth files, raw profiles, or sensitive command arguments.

## Testing

Use synthetic output and fake ports. CI must not invoke a real WSL distribution, VPN, Tinyproxy service, profile, or internal endpoint. Record Windows/WSL acceptance separately.

Follow root `AGENTS.md` and `docs/architecture/ARCHITECTURE.md`; this scoped file does not weaken them.
