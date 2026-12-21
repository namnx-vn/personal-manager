# Platform module

## Purpose and ownership

Own WSL command construction and reusable process spawn/output primitives for the Windows application. Keep OS-specific details out of feature domain code and eframe UI.

## Interfaces and dependencies

Accept executable names and argument lists as separate values. This module may use standard-library process and OS APIs; it must not depend on feature modules, app UI, credentials, or business state.

## Security and lifecycle

Never expose unrestricted shell execution to UI. Keep output bounded where applicable, use timeouts for one-shot calls, and redact secrets from diagnostics. Long-running VPN ownership and graceful shutdown must remain explicit. Never kill unrelated processes.

## Testing

Use synthetic child processes and fixed arguments. Do not run WSL, VPN, or destructive OS operations in CI.

Follow root `AGENTS.md` and `docs/architecture/ARCHITECTURE.md`; this scoped file does not weaken them.
