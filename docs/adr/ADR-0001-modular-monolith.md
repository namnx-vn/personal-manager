# ADR-0001: Modular monolith and internal feature boundaries

- **ID:** ADR-0001
- **Title:** Modular monolith and internal feature boundaries
- **Status:** Accepted
- **Approval status:** Approved by user instruction on 2026-12-18 to implement the full architecture prompt after discovery.

## Context

The repository is one Rust 2021 eframe binary with VPN, settings, credentials, process integration and browser launch in a single source file. It has no existing workspace or crate boundaries. Moving to Tauri, introducing a database, or creating crates for future modules would increase migration scope without current consumers.

## Decision

Keep one Cargo package and the current runtime. Split the application into private app, feature, platform, settings, and security modules. Network uses domain/application/infrastructure submodules. Inject the concrete adapters from the composition root through narrow application ports. Add Cargo crates only when a demonstrated boundary justifies them.

## Alternatives

- Create the complete proposed multi-crate workspace immediately.
- Migrate to Tauri and separate frontend/backend packages.
- Keep the single-file application without internal ownership boundaries.

## Rationale

The decision preserves current behavior and dependencies while creating enforceable ownership through Rust visibility, explicit ports, Cargo metadata checks, and documented exceptions. It avoids empty future crates and a framework migration.

## Consequences

Cargo enforces direct package dependencies but cannot enforce module edges inside one crate. Internal boundaries use private modules, narrow APIs, source review, and targeted tests. The Network feature remains able to use a typed process and event boundary without a general event bus.

## Migration strategy

Characterize existing behavior, extract settings/security/platform adapters, move network/browser ownership, keep UI handlers thin, and wire dependencies in bootstrap. Validate each slice and preserve config compatibility.

## Rollback strategy

Revert a task-sized extraction while preserving unrelated user changes. No commit, push, deployment, live network change, or dependency installation is authorized by this ADR.
