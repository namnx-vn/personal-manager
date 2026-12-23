# Module boundaries

| Owner | Owns | May depend on | Must not own |
|---|---|---|---|
| `src/app` | Slint desktop lifecycle, app state, event routing, dependency construction | Feature application ports, settings and credential ports at composition root, Slint | WSL command construction, keyring implementation details in app workflows, VPN business rules |
| `src/features/network/domain.rs` | Connection states, health values, pure status interpretation | Standard library | Slint, WSL, shell, keyring, filesystem, concrete adapters |
| `src/features/network/application.rs` | Network use-case port and event boundary | Network domain types | Concrete process adapters |
| `src/features/network/infrastructure.rs` | WSL implementation, OpenVPN/Tinyproxy checks and process streaming | Network application port, platform | UI widgets, another feature's private implementation |
| `src/features/browser.rs` | Chrome Dev capability and fixed launcher policy | Platform process port | Generic shell execution, VPN state |
| `src/features/projects.rs` | Local project folder listing and folder launch actions | Platform process port, filesystem | UI widgets, arbitrary shell execution |
| `src/platform` | WSL command builder and process capture/spawn primitives | Standard library and OS APIs | Feature state or UI |
| `src/core` | Shared cancellation token | Standard library | Feature rules or concrete adapters |
| `src/settings` | Config schema and JSON persistence | serde, serde_json, standard library | Secret storage |
| `src/security` | Windows credential adapter and secret handling | keyring, zeroize | Config JSON, feature UI |
| `src/app/ui.rs`, `src/app/ui/controller.rs`, `ui/` | Slint setup, rendering, callbacks, event delivery, and state mapping | App-facing types and Slint | Concrete OS adapters or shell construction |

Network remains a complex feature with the standard `domain` / `application` / `infrastructure` split. Simple features stay flat until a second layer has a real purpose. Feature-specific event and command types remain with their owner; do not move them into a shared crate preemptively.

The Rust package currently compiles as one crate, so Cargo cannot enforce these internal edges. Keep internal modules private, use narrow `pub(crate)` APIs only where required, and review source ownership in code review. No crate-level dependency exception is approved.
