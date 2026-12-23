# Desktop application module

## Purpose

Own the Slint lifecycle, application state, event routing, thin UI orchestration, and composition root.

## Ownership and interfaces

- `mod.rs` owns desktop state and routes feature events to UI state.
- `ui.rs` includes generated Slint modules and starts the controller. `ui/controller.rs` owns callback wiring, event delivery, and mapping between app state and generated Slint models. Declarative visuals live in `ui/app-window.slint`.
- `bootstrap.rs` is the composition root and constructs concrete adapters.
- Feature-specific rules remain in their owning feature.

## Dependencies

Application workflows depend on narrow feature/settings/credential ports. Concrete adapter construction is allowed only in `bootstrap.rs`. UI may use Slint and app-facing types. Do not call `Command`, keyring, or OS APIs from UI handlers.

## Testing and security

Test state/event mapping without starting WSL, VPN, Tinyproxy, or Chrome. Preserve auto-connect and settings behavior. Never put secrets in logs or invoke live network/firewall changes in tests.

Follow root `AGENTS.md` and `docs/architecture/ARCHITECTURE.md`; this scoped file does not weaken them.
