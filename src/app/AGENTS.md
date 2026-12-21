# Desktop application module

## Purpose

Own the eframe lifecycle, application state, event routing, thin UI orchestration, and composition root.

## Ownership and interfaces

- `mod.rs` owns desktop state and routes feature events to UI state.
- `ui.rs` organizes `ui/theme.rs`, `ui/components.rs`, and `ui/pages.rs`; those modules own egui rendering and capture user actions.
- `bootstrap.rs` is the composition root and constructs concrete adapters.
- Feature-specific rules remain in their owning feature.

## Dependencies

Application workflows depend on narrow feature/settings/credential ports. Concrete adapter construction is allowed only in `bootstrap.rs`. UI may use egui and app-facing types. Do not call `Command`, keyring, or OS APIs from UI handlers.

## Testing and security

Test state/event mapping without starting WSL, VPN, Tinyproxy, or Chrome. Preserve auto-connect and settings behavior. Never put secrets in logs or invoke live network/firewall changes in tests.

Follow root `AGENTS.md` and `docs/architecture/ARCHITECTURE.md`; this scoped file does not weaken them.
