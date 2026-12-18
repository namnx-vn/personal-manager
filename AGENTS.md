# Personal VPN Manager — Agent instructions

## Objective
Personal Windows desktop app in Rust to manage company OpenVPN inside WSL2, with Chrome opt-in HTTP proxy via Tinyproxy/FoxyProxy. Preserve Windows host routing; no Docker, Electron or cloud dependency. Do not claim all Chrome traffic is captured.

## Baseline
v0.1.1, source archive inspected. Rust edition 2021; eframe 0.31, keyring 3 windows-native, serde/serde_json 1, zeroize 1. Windows build/runtime NOT_VERIFIED. Read README.md, Cargo.toml, src/main.rs, start.sh, stop.sh before edits. See CONTEXT.md for evidence and roadmap.

## Rules
- Preserve existing user changes; audit before implementation. Use small changes and tests. Do not invent successful build or VPN evidence.
- Never commit VPN profiles, embedded keys, passwords, auth files, internal URLs or raw logs. Never send them externally. Use synthetic fixtures. Do not disable TLS verification.
- Only trusted user-selected OpenVPN profiles; they can contain executable hooks. WSL root execution is privileged; validate inputs and audit profile safety. No broad process killing or global firewall flush.
- Keep credentials in Windows Credential Manager; no command-line passwords, plaintext persistent files or secret logs. Review temporary credential lifecycle and crash cleanup.
- Keep proxy loopback-only, no Windows global proxy changes. Fail closed for managed proxy traffic; distinguish VPN health from actual end-to-end connectivity. Do not claim a kill switch until tested.
- Do not commit, push or deploy without user approval. Ask before changing real network/firewall or installing certificates. Respect company IT policy.
- Run cargo fmt --check, cargo check, cargo clippy and cargo test where possible; record blockers and Windows manual acceptance results separately.
- Update CONTEXT.md with durable decisions, changed files, tests, blockers and next action after meaningful work.
