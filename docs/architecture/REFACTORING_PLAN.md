# Architecture assessment and refactoring plan

> Historical record of the initial eframe modularization. ADR-0002 later replaced eframe with Slint; use the current architecture baseline for active UI ownership and dependency rules.

**Status:** RUST-00 complete; architecture approved by the user on 2026-12-18; implementation in progress. Windows/WSL runtime acceptance is not implied by source-level checks.

## Repository baseline

- Git branch `master`; HEAD `342e532f2e9242a9336e7deed623cbfa08796349c576be946fe73eec556b4fea`, same as `origin/master` after `git pull --ff-only` reported `Already up to date`.
- Before implementation, the working tree contained user edits to `AGENTS.md`, `CONTEXT.md`, `README.md`, `src/main.rs`, and an untracked `docs/` tree. Those inputs were preserved. No commit, push, or deploy was performed.
- One Rust 2021 package and binary, `personal-manager` 0.1.1. Direct dependencies remain eframe, keyring, serde, serde_json, and zeroize. `Cargo.lock` exists. No toolchain pin, workspace, CI, frontend, Tauri IPC, database, or prior Rust tests existed.
- The app was a 1,055-line `src/main.rs` containing eframe UI, settings, keyring access, WSL process control, VPN status, health checks, Chrome launch, and event handling. `start.sh` / `stop.sh` are bundled WSL scripts.
- Existing planning evidence is preserved in `docs/Personal_Manager_Plan/` and `docs/personal-workbench-plan.md`; those product plans do not authorize new product features or network behavior.

## Functional source baseline

Source contains Overview, VPN, Chrome Dev, and Settings pages. Settings remain JSON at `%LOCALAPPDATA%/PersonalVPNManager/config.json`; the VPN password remains in Windows Credential Manager. VPN management invokes WSL as root, writes credentials to stdin, and streams child output through an in-process channel. Chrome Dev uses its isolated profile and `--disable-web-security`.

Health checks are limited to tun0 IPv4, Tinyproxy service status, and Windows loopback TCP port 8888. They do not verify internal access, DNS, end-to-end proxy routing, or fail-closed behavior. Tinyproxy starts before tunnel readiness. There is no kill switch and app shutdown is not verified to disconnect VPN. Static source behavior is not a Windows/WSL runtime acceptance result.

## Current source inventory and classification

| Capability | Current owner | Classification | Evidence / notes |
|---|---|---|---|
| eframe shell and pages | `src/app/ui.rs`, `src/app/ui/`, `src/app/mod.rs` | KEEP / MOVE / EXTEND | Theme, components and pages are separated; existing Overview, VPN, Browser, Settings UI retained. |
| App state and composition | `src/app/mod.rs`, `src/app/bootstrap.rs` | REFACTOR_MINIMAL | App state/event routing separated; adapters injected from bootstrap. |
| Network lifecycle | `src/features/network/` | REFACTOR_REQUIRED, source extraction done | Typed state/events/errors and WSL adapter; runtime remains unverified. |
| Process/WSL integration | `src/platform/` | REFACTOR_REQUIRED, source extraction done | Structured args, child ownership, one-shot timeout, cancellation token. |
| Settings JSON | `src/settings/mod.rs` | MOVE / REFACTOR_MINIMAL | Existing schema/path preserved; atomic writes/migrations remain future risk work. |
| Windows credential access | `src/security/mod.rs` | MOVE / REFACTOR_MINIMAL | Keyring service/account preserved; save failure now zeroizes UI buffer. |
| Chrome Dev | `src/features/browser.rs` | MOVE / REUSE | Existing fixed path/flags retained; actual launch not tested. |
| WSL scripts | `start.sh`, `stop.sh` | KEEP | Existing operations retained. Tinyproxy ownership and startup ordering remain known risks. |
| Future workbench modules | Dashboard planned tiles and product docs | NEW / BLOCKED | No projects, tasks, Git, automation, finance, or vault implementation added. |
| Tests, governance, validator, CI | `tests/`, `docs/architecture/`, `scripts/architecture/`, `.github/` | NEW | Added as part of this approved architecture work. |
| Deprecation | None | — | No current implementation was identified for deprecation. |

## Current dependency graph

```mermaid
flowchart TD
    Main["src/main.rs"] --> Bootstrap["app/bootstrap.rs"]
    Bootstrap --> App["app/mod.rs and app/ui.rs"]
    App --> Ports["Network, Browser, Settings, Credential ports"]
    Bootstrap --> Adapters["WslNetworkService, ChromeDevLauncher, JsonSettingsStore, WindowsCredentialStore"]
    Adapters --> Platform["platform/process.rs and platform/wsl.rs"]
    Network["features/network/domain.rs"] --> App
    NetworkInfra["features/network/infrastructure.rs"] --> Platform
    Platform --> Core["core/cancellation.rs"]
    App --> Core
    Settings["settings/mod.rs"] --> Serde["serde / serde_json"]
    Security["security/mod.rs"] --> Keyring["keyring / zeroize"]
    UI["app/ui.rs"] --> Eframe["eframe / egui"]
```

Cargo metadata confirms one package, so there are no crate cycles. Internal module boundaries are private-by-default and use narrow ports. Cargo metadata cannot validate semantic Rust module edges within this single package; the validator checks package dependencies/ownership/docs, while Rust privacy, compilation, tests, and source review cover internal structure.

## Current-to-target mapping

| Before extraction | Current owner | Notes |
|---|---|---|
| `main.rs::App`, `Page`, event handling | `src/app/mod.rs` | UI update loop and app state remain in the desktop layer. |
| `set_theme`, components, page renderers | `src/app/ui/theme.rs`, `components.rs`, `pages.rs` | egui presentation separated from service adapters and split by responsibility. |
| inline `Config`, load/save path | `src/settings/mod.rs` | Existing config fields and JSON location retained. |
| inline keyring `entry()` | `src/security/mod.rs` | Windows Credential Manager adapter injected via `CredentialPort`. |
| inline `wsl()` and `Command` calls | `src/platform/wsl.rs`, `src/platform/process.rs` | ProcessSpec carries executable and args separately; output capture supports timeout/cancel. |
| inline connect/check/stop and log parsing | `src/features/network/` | Network domain, application port, and WSL infrastructure adapter. |
| inline Chrome `Command::spawn` | `src/features/browser.rs` | Browser port and fixed Chrome Dev adapter. |
| direct construction in `App::new` | `src/app/bootstrap.rs` | Concrete adapters are composed once and injected. |
| none | `src/core/cancellation.rs` | Shared cancellation primitive justified by app and platform use. |

No workspace extraction is justified yet. New crates for platform, storage, security, contracts, testing, or future features are deferred until a real independent reuse/isolation boundary exists.

## Gap and risk register

| Gap / risk | Current handling | Follow-up / limit |
|---|---|---|
| VPN status is log-derived | Typed `ConnectionState` preserves the existing log interpretation | Does not prove tunnel or internal connectivity. |
| Health is local-only | `NetworkHealth` names the three existing checks | No internal request, DNS, route, or proxy protection claim. |
| Tinyproxy shared-service ownership | Existing start/stop script behavior preserved | Do not run with a shared service until ownership is clarified; do not change live service here. |
| Privileged OpenVPN profile hooks | Scoped module docs require trusted profiles and WSL root awareness | Profile audit/file picker is not implemented. |
| Process lifecycle | Child is owned by a background reader/wait worker; stop uses existing graceful WSL script; one-shot checks have timeout/cancel | No Windows/WSL runtime supervision or app-exit guarantee has been verified. |
| Credential/temp-file lifecycle | UI password is zeroized after save attempts; WSL credentials use stdin; username/profile log text is redacted | WSL temporary auth-file crash cleanup remains an existing limitation. |
| Configuration durability | Existing JSON schema and path retained | Writes are not atomic; malformed/unreadable config still falls back to defaults. Track separately from source movement. |
| Error/log structure | Network process events retain stdout/stderr type; network launch errors are typed | Some settings/credential boundary errors remain user-facing strings. No external logging service exists. |
| Internal module enforcement | Cargo metadata check, module ownership files, import checks, Rust privacy | The source scanner is intentionally limited and is not a full Rust AST parser. |
| CI and platform evidence | Windows workflow added; no live VPN operation in CI | Workflow has not been run by GitHub. Manual visual/Chrome/WSL checks remain pending. |

## Detailed task plan

Every task is independently scoped. Out of scope for all tasks unless separately approved: feature expansion, framework/database migration, live firewall/routing changes, real company VPN actions in CI, dependency additions to the application, commits, pushes, and deploys. Rollback is task-local and must preserve the pre-existing dirty tree.

### RUST-00 — Repository discovery and baseline

- **Status:** DONE.
- **Objective / anchors → target:** Audit prior monolith symbols (`Config`, `App::connect`, `App::check`, `App::stop`, page renderers, `main`), manifests, scripts, Git and existing plans → this report and current inventory.
- **Dependencies / scope:** None; read-only repository discovery.
- **Steps:** Read applicable instructions; inspect Git and Cargo; map source and plans; classify components; record security/runtime limits.
- **Acceptance / tests:** Actual paths and symbols recorded; no invented runtime evidence. No feature tests required.
- **Security:** No real profile, credential or raw log copied.
- **Rollback / evidence:** No source changes to roll back; Git status, `cargo metadata`, `cargo tree`, and source scan recorded.

### RUST-01 — Architecture design and approval

- **Status:** DONE (user approved full prompt on 2026-12-18).
- **Objective / anchors → target:** Monolithic `src/main.rs` and one package → approved private-module modular monolith in `src/app`, `src/features`, `src/platform`, `src/settings`, `src/security`, and `src/core`.
- **Dependencies / scope:** RUST-00; preserve Rust/eframe, config/keyring, WSL and browser behavior.
- **Steps:** Select internal modules over speculative workspace; record dependency direction, security rules, and crate deferrals.
- **Acceptance / tests:** ADR and machine baseline reflect the approved single-package decision; no test needed for decision text.
- **Security:** Preserve VPN/profile/proxy constraints.
- **Rollback / evidence:** Supersede ADR with a new approved ADR if changed; user instruction is approval evidence.

### RUST-02 — Characterization and regression tests

- **Status:** PARTIAL.
- **Objective / anchors → target:** Prior config/state/log parsing and command assumptions → pure unit tests in `src/settings`, `src/features/network`, `src/features/browser`, `src/platform`.
- **Dependencies / scope:** RUST-01; test defaults, secret exclusion, state mapping, argument policy, process capture/cancel, and log redaction.
- **Steps:** Add synthetic tests without a VPN profile, keyring access, or real WSL operation.
- **Acceptance / tests:** Current tests pass; full old/new GUI and Windows runtime characterization remains pending.
- **Security:** Fixtures contain only synthetic data; process tests launch only local echo/sleep commands.
- **Rollback / evidence:** Remove only test additions if needed; current `cargo test` output recorded below.

### RUST-03 — Cargo workspace organization

- **Status:** DEFERRED by approved design.
- **Objective / anchors → target:** One `Cargo.toml`/binary → remain one package; do not create `apps/desktop` or placeholder crates now.
- **Dependencies / scope:** Revisit only with demonstrated independent reuse, isolation, or platform compilation needs.
- **Steps:** Keep Cargo metadata exact to the approved package/dependency allowlist.
- **Acceptance / tests:** Architecture check rejects unapproved crates and dependencies.
- **Security:** No dependency or build graph expansion.
- **Rollback / evidence:** Not applicable while deferred; decision and validator evidence are recorded.

### RUST-04 — Core primitives and typed errors

- **Status:** PARTIAL.
- **Objective / anchors → target:** String status and tuple health → `ConnectionState`, `NetworkHealth`, `NetworkError`, shared `CancellationToken`.
- **Dependencies / scope:** RUST-02; keep primitives to genuinely shared state/cancellation needs.
- **Steps:** Add pure types and transition tests; use standard `io::Error` at process boundary.
- **Acceptance / tests:** Status interpretation and cancellation-sharing tests pass; some settings/credential errors remain strings at UI boundary.
- **Security:** Errors must not include passwords or process arguments.
- **Rollback / evidence:** Revert only typed mapping; test output and source files recorded.

### RUST-05 — Platform process runner and WSL integration

- **Status:** PARTIAL.
- **Objective / anchors → target:** Inline WSL `Command`, child pipes and `output()` → `ProcessSpec`, `ManagedProcess`, cancellation/timeout capture, and WSL builder in `src/platform`.
- **Dependencies / scope:** RUST-01/02; support argv, cwd/env options, stdio, exit status, cancellation and one-shot timeout for current capabilities.
- **Steps:** Centralize spawn/capture; keep Network as supervisor of the managed long-running child; use existing stop script for graceful VPN stop.
- **Acceptance / tests:** Synthetic capture and cancellation tests pass; no live WSL or unrelated process termination.
- **Security:** No shell string interpolation, command-line password, or broad process killing. Secret args are not logged.
- **Rollback / evidence:** Restore only prior process adapters if needed; test and clippy output recorded. WSL runtime remains unverified.

### RUST-06 — Storage and secure credential management

- **Status:** PARTIAL.
- **Objective / anchors → target:** Inline config path/keyring operations → `JsonSettingsStore`, `SettingsPort`, `WindowsCredentialStore`, `CredentialPort`.
- **Dependencies / scope:** RUST-02; preserve JSON path/schema and keyring service/account.
- **Steps:** Move read/write and credential calls; inject ports; zeroize UI buffer after all save attempts.
- **Acceptance / tests:** Config default/schema and secret omission tests pass; keyring runtime is not exercised here.
- **Security:** No plaintext password persistence or argument transfer; review WSL temp auth lifecycle separately.
- **Rollback / evidence:** Keep schema backward compatible; tests and source review recorded. Atomic write remains a separate gap.

### RUST-07 — Network and VPN module

- **Status:** SOURCE EXTRACTION DONE; runtime pending.
- **Objective / anchors → target:** `App::connect`, `App::stop`, log interpretation and child event streams → Network domain/application/infrastructure module.
- **Dependencies / scope:** RUST-02, 04, 05, 06; preserve current connect/disconnect/session ownership.
- **Steps:** Route app actions through injected `NetworkPort`; type status, events and launch errors; keep WSL adapter behind feature port.
- **Acceptance / tests:** Existing action and log-state tests pass; actual Windows/WSL VPN behavior is not verified.
- **Security:** WSL root and trusted-profile rules remain; no kill switch or policy change.
- **Rollback / evidence:** Revert Network extraction only; cargo tests/build evidence below.

### RUST-08 — Tinyproxy and diagnostics

- **Status:** SOURCE EXTRACTION DONE; end-to-end behavior pending.
- **Objective / anchors → target:** `App::check` → Network diagnostics using typed `NetworkHealth` and process timeout.
- **Dependencies / scope:** RUST-05 and RUST-07; retain only the three current local checks.
- **Steps:** Move probe to Network adapter; cancel a pending check on disconnect; render the same bounded health summary.
- **Acceptance / tests:** Compile and UI types are verified; no internal endpoint, DNS, route or fail-closed test added.
- **Security:** Proxy remains loopback-only; no firewall/host route changes.
- **Rollback / evidence:** Revert diagnostic adapter slice; local/runtime health remains NOT_VERIFIED.

### RUST-09 — Browser and Chrome Dev module

- **Status:** SOURCE EXTRACTION DONE; launch acceptance pending.
- **Objective / anchors → target:** `App::open_chrome_dev` → `ChromeDevLauncher` behind `BrowserPort`.
- **Dependencies / scope:** RUST-02/05; preserve fixed executable, isolated profile, and security-disabled flag.
- **Steps:** Move arguments to Browser feature and process adapter; keep UI warning.
- **Acceptance / tests:** Argument-policy test passes; no browser launch performed.
- **Security:** Do not claim all browser traffic is captured; do not use this profile for regular browsing.
- **Rollback / evidence:** Restore prior action if regression; test output recorded; manual click remains pending.

### RUST-10 — Commands and IPC contracts

- **Status:** RE-SCOPED / DONE for current app boundary.
- **Objective / anchors → target:** No Tauri or IPC existed; eframe action handlers now call app workflows through narrow feature ports.
- **Dependencies / scope:** RUST-07/09; do not introduce a transport, command bus, or Tauri layer.
- **Steps:** Keep UI handlers thin and events Network-owned.
- **Acceptance / tests:** Compilation and module source review; no IPC tests apply.
- **Security:** No arbitrary shell reachable from UI.
- **Rollback / evidence:** Task-local UI/action restoration; source graph and validation recorded.

### RUST-11 — Bootstrap and dependency injection

- **Status:** DONE at source level.
- **Objective / anchors → target:** `App::new()` constructed/loaded dependencies inline → `app::bootstrap::create_app()` composes concrete adapters and injects ports.
- **Dependencies / scope:** RUST-05 through RUST-10; no global state.
- **Steps:** Construct JSON, keyring, WSL network and Chrome adapters once; keep workflows consuming ports.
- **Acceptance / tests:** App builds and test suite passes; fake-driven full app state tests remain a possible next improvement.
- **Security:** Credentials are not exposed through UI-to-process args; no hidden global mutable state.
- **Rollback / evidence:** Restore constructor wiring only; check/test results below.

### RUST-12 — Architecture documentation and AGENTS

- **Status:** DONE, with implementation evidence still being finalized.
- **Objective / anchors → target:** Existing root rules and planning docs → canonical architecture docs, ADR, root instructions, and scoped app/network/browser/platform instructions.
- **Dependencies / scope:** RUST-01; preserve all pre-existing instructions and user plans.
- **Steps:** Add canonical references, module ownership, security/testing rules, and a machine baseline.
- **Acceptance / tests:** Architecture validator requires the documented files and scoped instructions.
- **Security:** No secrets or real profile data in docs.
- **Rollback / evidence:** Remove only newly introduced sections/files; validator and diff review evidence below.

### RUST-13 — Automated architecture enforcement

- **Status:** DONE for package/docs and declared source checks.
- **Objective / anchors → target:** No prior checker → PowerShell validator using Cargo metadata, required paths, dependency allowlist, and limited import-prefix checks.
- **Dependencies / scope:** RUST-12; positive/negative fixtures under `tests/architecture/fixtures`.
- **Steps:** Parse machine baseline, query Cargo metadata, enforce package/dependency/doc ownership, check source boundary fixtures.
- **Acceptance / tests:** Actual validator and both fixture polarities pass; a forbidden dependency fixture is rejected. Rust module semantics remain protected by privacy/compilation/review, not regex-only claims.
- **Security:** Checks cannot be bypassed or silently weakened.
- **Rollback / evidence:** Remove checker only by approved architecture change; PowerShell output recorded below.

### RUST-14 — CI quality gates

- **Status:** WORKFLOW ADDED; hosted CI pending.
- **Objective / anchors → target:** No existing `.github/workflows` → Windows quality workflow.
- **Dependencies / scope:** RUST-13; run architecture checks, format, clippy, tests, release build, and cargo-audit.
- **Steps:** Add Windows runner using existing stable Rust stack and safe synthetic tests.
- **Acceptance / tests:** Workflow YAML reviewed locally; no GitHub run evidence yet. Frontend lint/typecheck/tests do not apply because no frontend exists.
- **Security:** CI does not connect VPN or mutate OS network/firewall; no repo permissions changed.
- **Rollback / evidence:** Remove only workflow if rejected; hosted run pending. `cargo audit` installation requires CI network access and has not run locally.

### RUST-15 — Integration and regression verification

- **Status:** DONE for portable source checks; Windows/WSL manual acceptance remains pending.
- **Objective / anchors → target:** Current eframe, config, credential, network and Chrome behavior → verify extracted modules preserve safe source-level contracts.
- **Dependencies / scope:** RUST-02 through RUST-14; run format/check/clippy/tests/build and architecture checks; do manual Windows/WSL acceptance separately.
- **Steps:** Complete local commands; inspect diff; record blockers and unverified interactions.
- **Acceptance / tests:** Commands listed below must pass; runtime is not claimed without manual evidence.
- **Security:** No live VPN, firewall, certificate, or external upload performed.
- **Rollback / evidence:** Task-sized rollback only; current command results below.

### RUST-16 — Final architecture baseline and handoff

- **Status:** DONE for source/documentation handoff; runtime acceptance remains pending.
- **Objective / anchors → target:** Current module tree and validation → reconciled baseline/handoff.
- **Dependencies / scope:** RUST-15; record exceptions, known limitations, current files, and next safe action.
- **Steps:** Update `CONTEXT.md`, progress, and this plan after verification.
- **Acceptance / tests:** Docs match actual source and command output; no unsupported security claims.
- **Security:** No secret/profile/log included.
- **Rollback / evidence:** Documentation-only corrections; mark completion only after the checks below are repeated.

## Verification record

Commands were run in the current Windows workspace after implementation. These results do not imply WSL/VPN/Chrome runtime acceptance.

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | PASS |
| `cargo check --workspace --locked --offline` | PASS |
| `cargo clippy --workspace --all-targets --locked --offline -- -D warnings` | PASS |
| `cargo test --workspace --locked --offline` | PASS; 15 tests, 0 failed |
| `cargo build --release --locked --offline` | PASS |
| `scripts/architecture/check_architecture.ps1` | PASS |
| `tests/architecture/test_architecture.ps1` | PASS; positive and negative fixtures |
| `git diff --check` | PASS |
| `cargo audit --version` | BLOCKED locally; `cargo-audit` is not installed. The Windows CI workflow installs it and runs the audit, but hosted CI has not run. No package was installed locally. |
| Windows GUI visual review, Chrome launch, WSL/VPN/proxy runtime | NOT RUN; requires separate manual acceptance. |

No new application dependency was added. No live VPN, WSL, Chrome, firewall, host proxy, route, or certificate action was performed. No commit, push, deploy, permission change, or branch-protection change was made.
