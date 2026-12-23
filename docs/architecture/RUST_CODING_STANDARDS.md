# Rust coding standards

Follow [ARCHITECTURE.md](ARCHITECTURE.md) and the root [AGENTS.md](../../AGENTS.md).

- Use idiomatic Rust, typed errors at feature boundaries, and `Result` / `Option` for fallible operations.
- Keep visibility private by default; use narrow ports where dependency inversion or tests need them.
- Keep pure rules separate from process, filesystem, credential, and UI effects.
- Keep blocking work off the Slint event-loop thread. Apply worker results through the UI event bridge. Do not hold synchronous locks across async work.
- Avoid unnecessary traits, clones, `Arc`, globals, and general utility modules.
- Never use runtime `unwrap()` / `expect()` for external operations, hardcode credentials, persist secrets in plaintext, or log sensitive arguments.
- Keep process arguments structured. Do not expose arbitrary shell execution through the UI.
- Use existing compatible dependencies; do not add one without approval.

The full policy is in root agent instructions and the corresponding architecture/security documents, rather than duplicated here.
