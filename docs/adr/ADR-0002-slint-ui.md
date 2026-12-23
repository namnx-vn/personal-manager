# ADR-0002: Replace eframe with a Slint desktop UI

- **ID:** ADR-0002
- **Title:** Replace eframe with a Slint desktop UI
- **Status:** Accepted
- **Approval status:** Approved by user on 2026-12-22 ("approve, please help me implement")

## Context

Personal Manager is a single Rust 2021 binary using eframe/egui. `src/main.rs` creates the native window and `src/app/mod.rs` owns eframe lifecycle, application state, event handling, and calls into the UI pages. There is no `src/lib.rs`, separate CLI, Tokio runtime, or async-std runtime.

The existing feature modules expose narrow ports for Network, Browser, and Projects. Settings and Credential Manager adapters are injected by `src/app/bootstrap.rs`. Network operations use standard-library worker threads and `std::sync::mpsc`; eframe currently drains network events during its update loop. Settings serialization, credential handling, process construction, and network policy are independent of egui and must remain intact.

At the time of this proposal, architecture baseline 1.0 named eframe as the desktop framework and allowlisted it as a direct dependency. User approval of this ADR authorized the framework and dependency change; baseline 1.1 now records Slint 1.19.1.

## Decision

Replace eframe/egui with Slint 1.19.1 as the application's only desktop UI framework. Keep the existing one-package modular monolith and retain feature, platform, settings, security, and core ownership.

- Keep the app composition root under `src/app`; keep Slint-specific callbacks and model mapping in the app UI layer.
- Put the Slint window and reusable visual components in declarative `.slint` files under a UI resource directory. Keep business rules and adapter calls in Rust application/controller code.
- Preserve the Network, Browser, and Projects ports and existing settings/credential formats. Do not expose credentials as Slint model properties or logs.
- Keep long-running process and network work off the Slint event loop. Preserve the existing worker-thread and channel behavior where practical, and add a narrow UI event bridge that applies state changes on the Slint event loop without blocking it.
- Use the official Slint Rust dependency and build integration. The Windows desktop build uses Slint's default Winit backend and a Slint window with a custom frameless title bar.
- Do not add UI for capabilities that are not implemented. Preserve the current safety notices and distinguish local proxy checks from end-to-end connectivity.

## Alternatives

- Keep eframe and improve its current UI. This avoids a framework migration but does not satisfy the requested Slint UI.
- Keep both eframe and Slint. This leaves two runtimes and duplicate UI dependencies without a user-facing need.
- Move to Tauri or a web UI. This adds a different runtime and is outside the requested stack.

## Rationale

The proposed change follows the explicit request to use Slint while retaining the existing modular monolith and feature contracts. Moving framework-specific rendering out of the application state layer limits coupling to Slint and keeps existing business logic reusable. A channel-driven bridge matches the current worker-thread model and avoids introducing Tokio solely for UI integration.

## Consequences

- The app lifecycle and all eframe widgets must be migrated; the current egui UI cannot be reused directly.
- Cargo dependencies, `build.rs`, generated Slint code, architecture dependency allowlists, module documentation, and the architecture validator's expected policy must be updated together after approval.
- Existing app tests should continue to exercise state and port interactions without starting WSL, VPN, Tinyproxy, Chrome, or a real UI runtime. Additional UI bridge tests should use synthetic events and state.
- Windows build and interactive UI startup require separate manual acceptance. Slint renderer availability, high-DPI behavior, resizing, callback execution, loading/error states, and window shutdown must be recorded rather than assumed.
- No CLI entry point needs preservation because the repository currently has only the desktop binary entry point.

## Implementation status

The app lifecycle, Overview, Network & VPN, Chrome Dev, Projects, and Settings screens are migrated. Rust state and feature ports stay outside the Slint view; the app UI controller binds real callbacks and applies worker events on the UI timer. The eframe dependency and widgets are removed. Formatting, offline check, Clippy, unit tests, and architecture checks pass. Interactive Windows GUI acceptance remains outstanding; see `CONTEXT.md` for the verification record.

## Rollback strategy

Revert the Slint integration and restore eframe dependencies, entry point, and UI layer from the pre-migration revision. Preserve unrelated local changes and the existing settings, security, platform, and feature implementations.

## Approval

Approved by the user on 2026-12-22. The baseline and implementation may now be updated according to this decision.
