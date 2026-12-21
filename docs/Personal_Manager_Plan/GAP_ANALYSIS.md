# Gap Analysis

## Delta summary

| Requirement | Old | Target | Current evidence | Classification |
| --- | --- | --- | --- | --- |
| REQ-01 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | Render Overview from existing state without blocking UI | Implemented in working tree: current VPN state, local VPN/proxy checks, Chrome Dev and Settings; other modules inert/Planned. Runtime acceptance remains NOT_VERIFIED. | PARTIAL |
| REQ-02 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | validate configuration and use OS credential storage, never plaintext | UNKNOWN — source audit required for settings and credential adapter | BLOCKED |
| REQ-03 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | own only spawned OpenVPN process, reconcile tunnel and process state | UNKNOWN — source audit required for VPN process adapter | BLOCKED |
| REQ-04 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | verify loopback listener, proxy request and approved internal route; fail closed on tunnel loss | UNKNOWN — source audit required for proxy adapter and health checks | BLOCKED |
| REQ-05 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | isolate user data directories and proxy flags; restrict debug endpoint to loopback | UNKNOWN — source audit required for browser launcher | BLOCKED |
| REQ-06 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | validate local paths and launch approved tools without shell interpolation | UNKNOWN — source audit required for project registry | BLOCKED |
| REQ-07 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | register typed commands with permission checks and keyboard navigation | UNKNOWN — source audit required for command registry and palette | BLOCKED |
| REQ-08 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | execute approved scripts with argument arrays, timeout and redacted output | UNKNOWN — source audit required for process runner | BLOCKED |
| REQ-09 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | read status without modifying files; gate pull on dirty tree and explicit confirmation | UNKNOWN — source audit required for git adapter | BLOCKED |
| REQ-10 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | sample bounded resource metrics and map listeners to process identity | UNKNOWN — source audit required for system metrics adapter | BLOCKED |
| REQ-11 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | perform transformations locally with size limits; JWT decoding is not verification | UNKNOWN — source audit required for local transformation utilities | BLOCKED |
| REQ-12 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | discover installed CLI and launch in approved project directory with explicit permissions | UNKNOWN — source audit required for agent process adapters | BLOCKED |
| REQ-13 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | store durable summaries locally, exclude secrets and require approval for external transfer | UNKNOWN — source audit required for session metadata store | BLOCKED |
| REQ-14 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | execute typed command DAG with timeouts, dependency failures and cancellation | UNKNOWN — source audit required for workflow scheduler | BLOCKED |
| REQ-15 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | compose approved commands and compensate only resources created by the run | UNKNOWN — source audit required for workflow presets | BLOCKED |
| REQ-16 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | store local Markdown with safe preview and indexed search | UNKNOWN — source audit required for knowledge storage | BLOCKED |
| REQ-17 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | validate destination and method, mask auth headers and separate environments | UNKNOWN — source audit required for HTTP request adapter | BLOCKED |
| REQ-18 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | persist local tasks and reminders with timezone-aware scheduling | UNKNOWN — source audit required for task store and reminder scheduler | BLOCKED |
| REQ-19 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | scope search to approved roots and preview writes before backup | UNKNOWN — source audit required for file index and backup adapter | BLOCKED |
| REQ-20 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | store manual entries in integer minor units with currency and local-only export | UNKNOWN — source audit required for finance ledger | BLOCKED |
| REQ-21 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | use OS-backed secret storage and restrict access to authorized commands | UNKNOWN — source audit required for vault reference UI | BLOCKED |
| REQ-22 | Existing behavior only observed for Settings/VPN/Chrome; other features not established. | verify packaging, migration, recovery and cross-module permission boundaries | UNKNOWN — source audit required for release pipeline and integration tests | BLOCKED |

## Blockers

- DEC-SOURCE — Repository and runtime: PM-01 source audit and Rust checks are complete; runtime acceptance remains pending. Audit future task scopes.
- DEC-DESIGN — Scope, UI and security approval: PM-01 screenshot integration is approved; other screens and high-risk network/security behavior remain gated.
