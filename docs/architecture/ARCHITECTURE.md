# Architecture

**Status:** Approved baseline, version 1.1. ADR-0002 was approved by the user on 2026-12-22 to replace eframe/egui with Slint.

## Purpose and runtime

Personal Manager is a local Windows desktop app written in Rust 2021 with Slint. Its current managed network feature invokes OpenVPN and Tinyproxy through WSL2. Chrome Dev is an opt-in launcher. ADR-0002 replaces eframe/egui with Slint while preserving the settings format, credential backend, process behavior, and network policy.

The repository is a modular monolith in one Cargo package. Feature ownership is expressed with private Rust modules. A new crate is added only when a concrete independent boundary justifies it; the target directory list is a map of ownership, not a list of empty crates.

## Layers and ownership

- **Desktop application (`src/app`)** owns the Slint lifecycle, application state, event handling, thin presentation orchestration, and the composition root.
- **Features (`src/features`)** own capability-specific rules, use cases, contracts, and UI-independent events. Network owns VPN lifecycle and proxy diagnostics. Browser owns the existing Chrome Dev action.
- **Platform (`src/platform`)** owns process primitives and Windows/WSL command construction.
- **Core (`src/core`)** owns the shared cancellation token used by app orchestration and the process adapter.
- **Settings (`src/settings`)** owns the existing JSON configuration model and persistence adapter.
- **Security (`src/security`)** owns Windows Credential Manager access and secret-memory handling.
- **UI (`src/app/ui.rs`, `ui/`)** owns Slint rendering and user input. `ui/app-window.slint` defines the window and visual components; the Rust UI controller maps callbacks and state to existing app actions. UI code does not construct infrastructure or execute shell text.

Network is a complex feature and uses `domain`, `application`, and `infrastructure` submodules. The domain owns typed connection state and health values. Application owns the feature port. Infrastructure implements it with WSL and platform facilities. Browser and settings remain flatter because additional layers would not currently add a useful boundary.

## Dependency direction

The composition root constructs settings, credential, network, browser, and project adapters and injects their application ports. Domain code has no operating-system, shell, Slint, storage, or credential dependency. Infrastructure implements application-owned ports. UI depends on app-facing types and actions.

No Tauri, web frontend, database, cloud service, or general plugin/event bus is part of the current architecture. The internal event channel remains specific to the Network feature. Slint callbacks stay in the app UI controller; worker events are applied on the Slint event-loop thread.

## Process and security boundary

Process creation is centralized under `src/platform`. Executables and arguments remain separate values; no arbitrary shell operation is exposed through UI. WSL root execution and selected OpenVPN profiles are privileged trust boundaries. OpenVPN profiles must be trusted because they can contain hooks. VPN status and local checks do not prove end-to-end connectivity. The loopback proxy remains opt-in and no Windows-wide proxy, route, firewall, or certificate changes are authorized by this architecture.

Credential and network invariants are in [SECURITY_RULES.md](SECURITY_RULES.md). Dependency direction is in [DEPENDENCY_RULES.md](DEPENDENCY_RULES.md). Detailed module ownership is in [MODULE_BOUNDARIES.md](MODULE_BOUNDARIES.md).

## Current limits

This baseline does not claim a verified kill switch, complete Chrome traffic capture, fail-closed VPN routing, app-exit disconnect, or internal network access. Windows and WSL acceptance remains a separate runtime verification item. See [TESTING_STRATEGY.md](TESTING_STRATEGY.md).
