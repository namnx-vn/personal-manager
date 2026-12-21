# Architecture rules

The approved architecture is described in [ARCHITECTURE.md](ARCHITECTURE.md), with machine-readable policy in [ARCHITECTURE_BASELINE.json](ARCHITECTURE_BASELINE.json).

- Every change has one owning module and layer.
- Inspect and reuse the owning module before adding another implementation.
- Domain code stays independent of infrastructure and UI.
- Application code depends on ports; concrete adapters are wired at bootstrap.
- Keep modules private by default and expose the smallest API needed by a caller.
- Add a crate only for an evidenced independent boundary; do not add placeholders.
- A feature plan cannot override the baseline. Resolve conflicts with an ADR and user approval before changing the baseline.
- Never silence or weaken an architecture check to make a change pass.
- Do not add dependencies, network/firewall behavior, or secret persistence without approval.

`scripts/architecture/check_architecture.ps1` validates Cargo package/dependency policy and required ownership documents. Rust privacy and compilation enforce internal module visibility. The checker documents its limits in [DEPENDENCY_RULES.md](DEPENDENCY_RULES.md); it is not a Rust semantic parser.
