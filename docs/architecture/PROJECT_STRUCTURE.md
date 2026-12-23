# Project structure

Current ownership map:

```text
src/
├── main.rs                    # Native entry point
├── app/                       # State, bootstrap and Slint lifecycle
│   └── ui.rs                  # Slint entry point; callbacks and event bridge in app/ui/controller.rs
├── core/                      # Shared cancellation primitive
├── features/
│   ├── browser.rs             # Fixed Chrome Dev launcher contract
│   ├── projects.rs            # Local project folder listing and launch actions
│   └── network/               # VPN and proxy diagnostics
├── platform/                  # WSL and process primitives
├── security/                  # Windows Credential Manager adapter
└── settings/                  # Existing JSON settings adapter
start.sh                       # Bundled WSL VPN start script
stop.sh                        # Bundled WSL VPN stop script
build.rs                       # Compile Slint UI markup
ui/app-window.slint            # Main window and reusable UI components
docs/architecture/             # Canonical architecture baseline
docs/adr/                      # Architecture decisions
scripts/architecture/          # Architecture validator
tests/architecture/            # Validator fixtures
```

There is one Cargo package and no frontend, Tauri, database, or workspace crate tree. Add directories only when an approved capability needs them. The module and crate ownership rules are in [MODULE_BOUNDARIES.md](MODULE_BOUNDARIES.md).
