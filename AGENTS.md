# Personal VPN Manager — Agent instructions

**Tradeoff:** These guidelines bias toward caution over speed. For trivial tasks, use judgment.

## 1. Think Before Coding

**Don't assume. Don't hide confusion. Surface tradeoffs.**

Before implementing:

- State your assumptions explicitly. If uncertain, ask.
- If multiple interpretations exist, present them—don't pick silently.
- If a simpler approach exists, say so. Push back when warranted.
- If something is unclear, stop. Name what's confusing. Ask.
- Before changing application code, check the current branch and pull its latest remote changes with `git pull --ff-only`. If local changes, divergence, or conflicts prevent a safe fast-forward, stop and report the situation before coding.

## 2. Simplicity First

**Minimum code that solves the problem. Nothing speculative.**

- No features beyond what was asked.
- No abstractions for single-use code.
- No "flexibility" or "configurability" that wasn't requested.
- No error handling for impossible scenarios.
- If you write 200 lines and it could be 50, rewrite it.

Ask yourself: "Would a senior engineer say this is overcomplicated?" If yes, simplify.

## 3. Surgical Changes

**Touch only what you must. Clean up only your own mess.**

When editing existing code:

- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor things that aren't broken.
- Match existing style, even if you'd do it differently.
- If you notice unrelated dead code, mention it—don't delete it.

When your changes create orphans:

- Remove imports, variables, and functions that your changes made unused.
- Don't remove pre-existing dead code unless asked.

The test: Every changed line should trace directly to the user's request.

## 4. Goal-Driven Execution

**Define success criteria. Loop until verified.**

Transform tasks into verifiable goals:

- "Add validation" → "Define invalid inputs, implement the rule, then verify the affected behavior"
- "Fix the bug" → "Reproduce the bug, implement the smallest fix, then verify the original failure no longer occurs"
- "Refactor X" → "Define behavior invariants, then run the existing checks before and after"

For multi-step tasks, state a brief plan:

```text
1. [Step] → verify: [check]
2. [Step] → verify: [check]
3. [Step] → verify: [check]
```

Strong success criteria let you loop independently. Weak criteria ("make it work") require constant clarification.

## Objective
Personal Windows desktop app in Rust to manage company OpenVPN inside WSL2, with Chrome opt-in HTTP proxy via Tinyproxy/FoxyProxy. Preserve Windows host routing; no Docker, Electron or cloud dependency. Do not claim all Chrome traffic is captured.

## Baseline
v0.1.1, source archive inspected. Rust edition 2021; Slint 1.19.1, keyring 3 windows-native, serde/serde_json 1, zeroize 1. Windows debug check/tests passed; interactive GUI/runtime NOT_VERIFIED. Read README.md, Cargo.toml, src/main.rs, start.sh, stop.sh before edits. See CONTEXT.md for evidence and roadmap.

## Rules
- Preserve existing user changes; audit before implementation. Use small changes and tests. Do not invent successful build or VPN evidence.
- Never commit VPN profiles, embedded keys, passwords, auth files, internal URLs or raw logs. Never send them externally. Use synthetic fixtures. Do not disable TLS verification.
- Only trusted user-selected OpenVPN profiles; they can contain executable hooks. WSL root execution is privileged; validate inputs and audit profile safety. No broad process killing or global firewall flush.
- Keep credentials in Windows Credential Manager; no command-line passwords, plaintext persistent files or secret logs. Review temporary credential lifecycle and crash cleanup.
- Keep proxy loopback-only, no Windows global proxy changes. Fail closed for managed proxy traffic; distinguish VPN health from actual end-to-end connectivity. Do not claim a kill switch until tested.
- Do not commit, push or deploy without user approval. Ask before changing real network/firewall or installing certificates. Respect company IT policy.
- Run cargo fmt --check, cargo check, cargo clippy and cargo test where possible; record blockers and Windows manual acceptance results separately.
- Update CONTEXT.md with durable decisions, changed files, tests, blockers and next action after meaningful work.

## Persistent architecture governance

All future implementations, bug fixes, refactorings, and new features must conform to the approved architecture baseline in `docs/architecture/ARCHITECTURE_BASELINE.json` and the human-readable rules in `docs/architecture/`. A feature implementation plan does not override architecture rules.

Before changing code, every agent must:

1. Read repository instructions, the architecture baseline, and applicable module `AGENTS.md` files.
2. Identify the owning module and architectural layer.
3. Inspect and reuse existing implementations before creating another.
4. Check allowed dependencies and preserve existing behavior.
5. Follow the approved module structure and add or update focused tests.
6. Run `scripts/architecture/check_architecture.ps1`, formatting, lint, and applicable tests.
7. Report architectural violations and verification limits.

If a task conflicts with the approved baseline, report the conflict and propose a documented resolution before modifying the architecture. Stop and request user approval before deviating from the baseline. Do not silently weaken, remove, bypass, or disable architecture checks to make a task pass. Significant architecture changes require an approved ADR. See `docs/architecture/ARCHITECTURE.md`, `docs/architecture/MODULE_CREATION_GUIDE.md`, and `docs/adr/README.md`.
