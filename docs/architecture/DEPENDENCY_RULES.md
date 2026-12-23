# Dependency rules

See [ARCHITECTURE.md](ARCHITECTURE.md) for the layer direction and [ARCHITECTURE_BASELINE.json](ARCHITECTURE_BASELINE.json) for the machine-readable package allowlist.

## Current Cargo boundary

`personal-manager` is the only package. Its direct dependencies are `slint`, `slint-build`, `keyring`, `serde`, `serde_json`, and `zeroize`. `slint-build` is used only by the build script. The architecture validator reads `cargo metadata --no-deps` and fails on unlisted packages or direct dependencies. Do not add a dependency without the authorization required by root `AGENTS.md`.

## Internal Rust modules

Cargo metadata cannot enforce dependencies among modules in a single crate. The compiler enforces Rust visibility; keep modules private by default and export only narrow application ports. Keep feature `domain` free of infrastructure imports. The validator checks package-level edges and ownership files; it does not pretend that regular-expression scanning can parse Rust semantics. Internal module dependencies require source review and targeted tests.

There are no approved Cargo dependency exceptions. `src/core` currently contains only the cancellation primitive shared between app orchestration and the process adapter; do not expand it into a feature dump. A future crate extraction requires evidence that independent ownership, reuse, build isolation, or platform gating pays for the additional package boundary. Do not create `contracts`, `testing`, storage, security, or future-feature crates solely to match a diagram.
