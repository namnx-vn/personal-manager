# Module creation guide

1. Read root `AGENTS.md`, [ARCHITECTURE.md](ARCHITECTURE.md), and the owning module's `AGENTS.md`.
2. Identify the owner and layer; inspect existing source before adding a parallel implementation.
3. State use cases, domain rules, ports, adapters, UI boundary, dependencies, security implications, and regression behavior in the task plan.
4. Keep a simple capability flat. For a complex feature, use `domain`, `application`, and `infrastructure` inside its owner.
5. Add a Cargo crate only when an evidenced boundary needs independent compilation, reuse, or platform isolation. Never add empty placeholders.
6. Add pure tests and synthetic fixtures; do not connect to company VPN, mutate firewall, or run destructive OS actions in CI.
7. Run architecture, formatting, lint, and applicable tests. Update docs and `CONTEXT.md` with actual evidence.
8. An architecture deviation needs a user-approved ADR before changing the baseline.

See [TESTING_STRATEGY.md](TESTING_STRATEGY.md) and [DEFINITION_OF_DONE.md](DEFINITION_OF_DONE.md).
