# Repository context

## Current checkout audit — 2026-12-18

- Checkout: `F:/out/personal-manager`, branch `master`, HEAD `342e532f2e9242a9336e7deed623cbfa08796349c576be946fe73eec556b4fea`; local `origin/master` points to the same revision.
- Working tree was already dirty: modified tracked `AGENTS.md`, `CONTEXT.md`, `README.md`, `src/main.rs`; untracked `docs/`. Findings describe that current working tree. No pull, build, test, app launch, Chrome launch, WSL command or VPN operation was run during this audit.
- Stack: Rust 2021, eframe 0.31, keyring 3 (`windows-native`), serde/serde_json and zeroize. Single Rust source file `src/main.rs`; no separate backend, DB, feature modules, localization catalog or IPC/API implementation.
- App pages: VPN, Chrome Dev and Settings. Reusable egui helpers and screen functions are recorded under ANCHOR-007. No Dashboard page or module registry.
- Settings: JSON at `%LOCALAPPDATA%/PersonalVPNManager/config.json` contains distro, profile path, username and auto-connect. Password uses Windows Credential Manager. Save/connect zeroize Rust password buffers; WSL uses a temporary auth file.
- Process boundary: app starts WSL with `wsl.exe -d <distro> -u root --exec`, passes credentials over stdin, and reads stdout/stderr. In-process UI events use `mpsc`; no named-pipe/socket, HTTP or separate CLI contract was found.
- VPN/proxy source: managed OpenVPN start/stop scripts use a PID file and process check. App health checks are tun0 IPv4, Tinyproxy service and Windows loopback port 8888. Tinyproxy starts before tunnel readiness; internal route/request and fail-closed behavior are absent from current source.
- Browser source: one fixed Chrome Dev launcher, separate `C:\chrome-dev` profile and `--disable-web-security`; no browser profile manager or proxy route verification.
- Test infrastructure: `src/main.rs` is the only Rust source; no `tests/`, test workflow, `#[test]`, fixture harness or Cargo dev-dependency was found. Historical check notes are in root `CONTEXT.md`; no checks were rerun for this discovery.

### Audited source reads

| Area | Evidence | Status |
| --- | --- | --- |
| Stack | `Cargo.toml:1-9`, `Cargo.lock` | Source inspected; no build run. |
| Settings and credentials | `src/main.rs:12-40,63-120` | Source inspected; runtime persistence not tested. |
| WSL/VPN process and events | `src/main.rs:41-78,122-222`; `start.sh:1-29`; `stop.sh:1-7` | Source inspected; runtime behavior not tested. |
| Health and UI | `src/main.rs:176-200,234-575,576-652` | Source inspected; UI not launched. |
| Browser | `src/main.rs:224-232,455-497` | Source inspected; Chrome not launched. |
| Tests and messages | repository file inventory and source scan | No test suite or message catalog found; UI strings are inline. |

### Existing capability matrix

| Requirement | Classification | Current evidence |
| --- | --- | --- |
| REQ-01 Shell & Dashboard | REUSE + NEW | Reuse current eframe shell/sidebar; Dashboard aggregation is absent. |
| REQ-02 Secure Settings | PARTIAL | JSON non-secret settings and keyring password exist; validation, runtime persistence and log-redaction acceptance remain unverified. |
| REQ-03 VPN lifecycle | PARTIAL | Managed WSL/OpenVPN start/stop and log-derived status exist; no adoption of existing sessions or runtime verification. |
| REQ-04 Proxy diagnostics | PARTIAL / GAP | Three local checks exist; no internal route probe or fail-closed behavior. |
| REQ-05 Browser profiles | PARTIAL / GAP | One Chrome Dev launcher exists; no profile registry or proxy routing verification. |
| REQ-06–REQ-22 | NEW / NOT ESTABLISHED | No matching feature implementation or data schema was found in this checkout. |

### Boundaries and open decisions

- No external API or stable IPC contract is present. Do not infer one from the process stdio implementation.
- No DB or feature data schema exists. New persistent features need an approved data model.
- Preserve the current Rust/eframe stack; the proposed module registry and typed command boundary remain unapproved.
- The 22 HTML screens remain proposed concepts. Review the linked dossier and approve relevant screen/state details before UI implementation.
- Preserve the current uncommitted source and docs. Before application edits, reconcile the working tree and execute the required fast-forward check.

## Original generated placeholders (superseded by the current audit above)

{'revision': 'unknown', 'access_status': 'NOT_VERIFIED', 'fingerprint': 'unavailable', 'instructions': 'Read AGENTS.md, manifests, current diff, IPC and tests from authorized Personal Manager checkout.'}

## Graph discovery (still unavailable)

{'adapter': 'not available', 'revision': 'unknown', 'freshness': 'NOT_AVAILABLE', 'query': 'Personal Manager module and process boundaries', 'findings': 'No project-specific index supplied; inspect imports and callers directly.'}

## Original empty source-read table

| ID | Kind | Locator | Status | Finding |
| --- | --- | --- | --- | --- |

## Original capability matrix (superseded by the current audit above)

| Requirement | Category | Status | Mechanism | Integration | Rationale |
| --- | --- | --- | --- | --- | --- |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | stack_build | NOT_VERIFIED | Audit stack_build in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | architecture | NOT_VERIFIED | Audit architecture in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | ui_components | NOT_VERIFIED | Audit ui_components in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | messages_i18n | NOT_VERIFIED | Audit messages_i18n in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | validation | NOT_VERIFIED | Audit validation in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | api_errors | NOT_VERIFIED | Audit api_errors in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | auth_scope | NOT_VERIFIED | Audit auth_scope in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | state_cache | NOT_VERIFIED | Audit state_cache in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | data_model | NOT_VERIFIED | Audit data_model in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | logging_privacy | NOT_VERIFIED | Audit logging_privacy in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | tests | NOT_VERIFIED | Audit tests in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | config_flags | NOT_VERIFIED | Audit config_flags in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |
| REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22 | integration_mock | NOT_VERIFIED | Audit integration_mock in existing Personal Manager checkout. | Record actual callsites and tests in P0. | Source and documentation not yet reconciled. |

## Message catalog and i18n

| ID | Catalog | Channel | Condition | Copy | Action | Locales | Status |
| --- | --- | --- | --- | --- | --- | --- | --- |

## Semantic review (declared)

{'status': 'NOT_VERIFIED', 'reviewer': 'Owner / independent reviewer after discovery', 'summary': 'Source-based independent review pending; concept scope and security gates reviewed only.', 'read_ids': [], 'findings': []}
