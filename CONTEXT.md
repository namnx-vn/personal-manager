# Development context — 2026-12-18

## Confirmed user goals
Native personal Windows Rust app; automatically start OpenVPN, save credentials, auto-login, display connection status in app. Existing setup uses Ubuntu WSL2, OpenVPN, Tinyproxy and FoxyProxy so selected Chrome traffic can use company VPN without changing Windows-wide routing. No Docker. Firewall management discussed as future capability, not implemented or approved in detail.

## Environment and setup
Windows PowerShell, VS Code/Codex, Ubuntu-24.04 WSL2 (verify installed). Install openvpn and tinyproxy in Ubuntu if absent. Existing profile is copied by user into ~/vpn/company.ovpn; use `realpath ~/vpn/company.ovpn` in Ubuntu to obtain actual Linux path. Do not bundle original profile. Tinyproxy intended settings: Port 8888, Listen 127.0.0.1, Allow 127.0.0.1. FoxyProxy HTTP 127.0.0.1:8888, no proxy credentials. Actual service configuration, WSL forwarding, DNS and VPN connectivity NOT_VERIFIED. Disconnect competing manually started VPN before managed test. Profile uses TUN, UDP, username/password; do not reproduce embedded keys or endpoints.

## Source evidence (v0.1.1 ZIP)
- Cargo.toml: package personal-manager 0.1.1, edition 2021; eframe 0.31; keyring 3 windows-native; serde 1 derive, serde_json 1, zeroize 1.
- src/main.rs: Config {distro, profile, username, auto}; path() uses %LOCALAPPDATA%/PersonalVPNManager/config.json. entry() uses service PersonalVPNManager, account vpn-password. wsl() invokes wsl.exe -d DISTRO -u root --, hidden console on Windows.
- App::new loads config and optionally connects. App::save stores password via keyring and zeroizes input; JSON contains non-password fields. App::connect starts embedded start.sh via bash -c, sends credentials over stdin, reads stdout/stderr in threads. App::stop invokes embedded stop.sh. App::check polls tun0 IPv4, tinyproxy service and Windows TCP port 8888. Event enum: Line, End, Stop, Health. eframe::App::update handles events, 3-second health polling while busy, 500-line in-memory log, 250ms repaint. Connected state comes from OpenVPN Initialization Sequence Completed; AUTH_FAILED/SIGUSR1/Inactivity timeout set interruption state. Internal network explicitly not tested.
- start.sh: umask 077, /run/personal-manager, flock, temporary auth file, trap cleanup, starts tinyproxy BEFORE openvpn, stores PID, waits for child. Uses --auth-nocache --auth-retry none. Temporary credential remains until cleanup. stop.sh checks PID and /proc/PID/comm then sends TERM. No kill switch.
- README.md: setup and build instructions. No Cargo.lock or tests in archive.

## Initial source archive blocker (historical)
- On 2026-12-18, `cargo build --release` could not fetch crates.io through the configured TLS proxy. That blocked the initial eframe source archive build at the time.
- This was superseded during the Slint migration on 2026-12-22: locked offline resolution, debug checks/tests, and an optimized release build all passed. Interactive GUI/runtime acceptance remains separate and NOT_VERIFIED.

## Known gaps / audit targets (initial source archive)
- Proxy starts before tunnel readiness and may route directly when VPN fails; highest security gap. Stop cleanup also stops shared tinyproxy service; assess ownership and preserve unrelated services.
- Root WSL invocation and arbitrary profile directives are trust boundaries. Review privileged hooks, file ownership, auth temp file lifetime, stale files and PID reuse. Existing PID check only checks process name.
- Status is string-based; health probes can be stale or reflect unrelated tunnel/proxy. No session generation ID, probe timeout for WSL command, robust lifecycle/exit handling or end-to-end verification. App close behavior not verified. UI can report OpenVPN connected while proxy health fails.
- Password keyring is single account; multi-profile credential isolation not implemented. Config save atomicity and error handling need review.
- No file picker, tray, toast, reconnect policy, firewall UI, automated startup registration, or installer. Startup shortcut is manual. No proof of DNS leak prevention or browser bypass protection. Interactive Windows GUI/runtime acceptance remains unverified.

## Proposed roadmap (not an approved detailed implementation plan)
P0: inspect actual workspace/diff, diagnose Cargo TLS, compile baseline, record environment and real service state. Add safe test fixtures and gitignore.
P1: typed connection state machine (Disconnected, Connecting, Connected, Degraded, Reconnecting, Disconnecting, Error), session-scoped events, bounded health checks, clear errors, configurable internal URL check via proxy, distinguish tunnel/service/port/end-to-end. No external health endpoint by default without user approval.
P2: lifecycle and credential hardening, managed process ownership, crash recovery, trusted profile import/file picker, profile-specific credentials, safe cleanup, explicit disconnect behavior. No automatic retry on auth failure; respect MFA and company policy.
P3: scoped fail-closed firewall for managed proxy, inspect actual interface/routes/DNS and nftables support first. Design for VPN-only egress, local client responses, approved DNS, no impact to OpenVPN transport or unrelated WSL apps. Test VPN down/up/reconnect and rollback. No global firewall flush. Explicit approval before applying live rules.
P4: UX (tray, Windows notifications, startup opt-in, settings, logs redaction, optional domain filtering). Tinyproxy cannot inspect encrypted HTTPS contents. Validate filter syntax against installed version.
P5: packaging, release build, Windows manual acceptance, optional installer. No claims of portability without testing.

## Acceptance checks
- cargo fmt --check; cargo check; cargo clippy --all-targets -- -D warnings; cargo test; cargo build --release.
- Windows: wsl -l -v; Test-NetConnection 127.0.0.1 -Port 8888; Ubuntu: ip addr show tun0; service tinyproxy status; ss -lntp. Verify actual routing and internal website via configured proxy. A public IP comparison alone is insufficient for split tunnel.
- Test valid/invalid credentials, missing profile, unavailable WSL, duplicate connection, VPN drop, proxy failure, disconnect, app exit/restart, credential deletion, no secret logging. Test no direct fallback once kill switch implemented, including DNS and IPv6 as applicable. Verify unrelated Windows traffic unaffected.
- Current next action: P0 baseline build and audit. No live firewall changes yet.

## Update — 2026-12-18 Tinyproxy and WSL connection diagnosis
- `start.sh` now restarts Tinyproxy before launching OpenVPN so edited Tinyproxy settings are loaded on app-managed connect. This assumes Tinyproxy is dedicated to this app; restart and cleanup can interrupt other clients.
- User-provided manual WSL output reached `Initialization Sequence Completed`; read-only checks found an OpenVPN process and a `tun0` IPv4 address. The app does not adopt manually launched sessions, so its UI can still say Disconnected.
- Root cause: `wsl()` used the `--` separator, which let WSL's default shell pre-process the `bash -c` script before Bash ran it. A Rust-to-WSL reproduction showed command substitutions and variable expansions becoming empty, leading `mktemp` to run before the directory existed and the credential redirection to use an empty path. `wsl()` now uses `--exec`; the script retains a random mode-600 auth file under the mode-700 `/run/personal-manager` directory.
- A synthetic Rust-to-WSL check using `--exec` confirmed username/password input arrives and the random mode-600 auth file is created correctly. `cargo build --target-dir .\target-rebuild -j 1` succeeded with the fix.
- No app-managed VPN connection was run by the agent because a manual OpenVPN session is active. Next: stop that session with Ctrl+C in its originating terminal, launch `target-rebuild\debug\personal-manager.exe`, and test one app-managed connection only if Tinyproxy is dedicated.

## Update — 2026-12-18 Chrome Dev launch button
- User requested a button-only launch action for their daily Chrome development command. Added **Open Chrome Dev (web security disabled)**, which directly spawns `C:\Program Files\Google\Chrome\Application\chrome.exe` with `--disable-web-security` and `--user-data-dir=C:\chrome-dev`; it does not use a shell and does not run automatically at app startup.
- The trailing backslash after the user's quoted profile argument was treated as stray formatting and is not passed to Chrome.
- README documents the isolated profile and warns that web security is disabled. No Chrome browsing, VPN, proxy or Windows-wide settings are changed by the button implementation.
- Checks passed: `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (0 tests present). No build errors.
- Manual click acceptance is still pending; the app was not launched to avoid opening Chrome on the user's desktop. Next: run the app and click the button to confirm Chrome opens with the dedicated profile.

## Update — 2026-12-18 interface refresh
- User requested a clean, modern interface that can grow with more personal tools. Added a fixed sidebar with VPN, Chrome Dev, and Settings pages; moved configuration out of the VPN view; grouped health checks and collapsed the connection log. Added a cool slate/teal theme, clearer spacing and a larger minimum window size. Existing VPN and Chrome actions remain in place; no dependency was added.
- Updated README with the page map. Changed files for this work: `src/main.rs`, `README.md`, and `CONTEXT.md`. The pre-existing user change to `AGENTS.md` and the prior Chrome button change remain preserved.
- Checks passed: `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (0 tests present).
- Manual visual and interaction review is pending. The app was not launched because its saved settings may enable VPN auto-connect. Next: inspect the UI manually after confirming auto-connect is off, then check the three pages and existing actions at minimum and wide window sizes.

## Update — 2026-12-18 dark theme
- User requested a dark theme. Kept the three-page layout and changed the palette to deep slate surfaces, light text, teal accents, and readable status colors. Primary action text uses a dark foreground for contrast on the brighter teal buttons.
- Updated README to describe the theme. No VPN, Chrome launch, settings, or credential behavior changed.
- Checks passed: `cargo fmt --check`, `cargo check`, `cargo clippy --all-targets -- -D warnings`, and `cargo test` (0 tests present).
- Manual visual review remains pending because launching the app may auto-connect VPN from saved settings. Next: inspect the dark theme on the app after confirming auto-connect is off.

## Update — 2026-12-18 Personal Workbench plan
- User requested a detailed plan for expanding the app into a local-first personal workbench. Added `docs/personal-workbench-plan.md` with product goals, module priorities, dashboard/command palette/work mode, staged roadmap, Rust/egui architecture, storage, security boundaries, acceptance criteria, risks and open decisions.
- Follow-up: added the concrete UI design spec to the plan: dark design tokens, Dashboard/Network/Project wireframes, component behavior, keyboard interactions, responsive/DPI guidance, states and design acceptance criteria.
- Plan preserves the current Rust/eframe Windows app and explicitly defers Electron/Tauri migration, arbitrary shell execution, unverified kill-switch claims and optional modules without confirmed need.
- Documentation-only change; no code tests run. Next: finish P0 VPN/process/proxy lifecycle audit, then scope Phase 1 Daily Workbench separately.

## Update — 2026-12-18 PM-00 repository discovery
- Audited current checkout at HEAD `342e532f2e9242a9336e7deed623cbfa08796349c576be946fe73eec556b4fea` on `master`; local `origin/master` points to the same revision. Pre-existing edits remain in `AGENTS.md`, `CONTEXT.md`, `README.md`, `src/main.rs`, and untracked `docs/`.
- At this stage the stack was Rust 2021/eframe 0.31 with keyring, serde/serde_json and zeroize; the app was a single `src/main.rs` binary with VPN, Chrome Dev and Settings pages. It used WSL child-process stdio, in-process mpsc events, JSON settings, Windows Credential Manager and one Chrome Dev launcher. There was no separate IPC/HTTP API, database schema, message catalog or Rust test suite.
- Reconciled plan evidence under `docs/Personal_Manager_Plan/`: added source anchors and current REQ-01–REQ-05 findings; documented REUSE/EXTEND/REFACTOR_MINIMAL/NEW/BLOCKED; clarified process boundary and test limitations. This folder differs from the requested `docs/plans/personal-manager/`; `docs/personal-workbench-plan.md` remains separate.
- No application code, dependency, VPN/network setting or build configuration changed. No cargo tests/build, app launch, Chrome launch, WSL command or VPN operation was run. Windows build/runtime and end-to-end proxy behavior remain NOT_VERIFIED.
- PM-00 discovery checkpoints are recorded in the plan progress log. PM-01 and later work remains blocked pending design/scope approval. Next: review the reconciled plan and resolve its canonical path/scope; before application edits, reconcile the dirty working tree and run the required `git pull --ff-only` check.

## Update — 2026-12-18 current code to design mapping
- Added `docs/Personal_Manager_Plan/design/CURRENT_CODE_MAPPING.md`, linking the current eframe shell/components and VPN, Settings, proxy-health and Chrome Dev code to the 22 proposed screens; linked all 22 per-screen component-mapping dossiers to the crosswalk.
- The map records source reuse, partial coverage, missing modules and visual token differences. The HTML files remain static proposals; failure states and design approvals are still open.
- Documentation only. No source/UI changes, builds, tests or runtime visual checks were made. Next: use this crosswalk to scope an approved screen task after resolving its design gate; keep PM-01 blocked until then.

## Update — 2026-12-18 Overview integration
- The user approved integrating the supplied dark dashboard screenshot into the current app. Scoped this to PM-01 only; broad module implementation remains gated.
- Added an Overview page and screenshot-inspired shell in `src/main.rs`. Active dashboard actions reuse current VPN state/health checks, the fixed Chrome Dev launcher, and existing VPN/Settings pages. Proposed modules without code are disabled and labeled Planned. No system metrics, work-mode values, project/activity data, service counts, internal-network checks, dependencies, credential changes or VPN process changes were added.
- The checked-in HTML `01.html` is a different static illustrative concept; the scoped target is the screenshot supplied in conversation. Design dossier and crosswalk now record this distinction and the safe degraded-state copy.
- Checks passed: `cargo fmt -- --check`, `cargo check --offline`, `cargo clippy --offline --all-targets -- -D warnings`, and `git diff --check`. No tests, app launch, VPN/WSL action, Chrome launch, unavailable-service simulation, or runtime screenshot were run. PM-01 acceptance and visual runtime behavior remain NOT_VERIFIED; it is not marked DONE. PM-02 and later remain gated.
- Changed for this request: `src/main.rs`, `README.md`, `CONTEXT.md`, and the scoped PM-01 task/readiness/progress plus relevant `plan-spec.json`, decision, source, gap, traceability, and design documents under `docs/Personal_Manager_Plan/`. Existing dirty changes were preserved.

## Update - 2026-12-18 architecture refactor and governance
- User approved implementation of the full architecture prompt after RUST-00 discovery. `git pull --ff-only` succeeded with `Already up to date` before source changes. Existing dirty changes and untracked product-plan docs were preserved; no commit, push, or deploy was made.
- Split the single-file app into `src/app` (injected app ports, bootstrap, state), `src/app/ui` (theme, components, page renderers), `src/features/network` (typed state/error/events, application port, WSL adapter), `src/features/browser`, `src/platform`, `src/settings`, `src/security`, and the shared `src/core/cancellation.rs` primitive. Kept the existing Rust/eframe package, Cargo dependencies, settings JSON schema/path, keyring identifiers, WSL scripts, VPN actions, and Chrome Dev arguments.
- Centralized process specification/spawn/output handling with structured arguments, NUL validation, cwd/env support, stdout/stderr capture, bounded one-shot timeout, cancellation, exit status, and child ownership. The app cancels pending diagnostics on disconnect. Network log events retain stream type and redact the configured username/profile. Password buffers use zeroizing storage and credentials continue over stdin.
- Added canonical docs under `docs/architecture/`, ADR-0001, root and scoped AGENTS instructions, a detailed RUST-00..16 plan, PowerShell architecture validation with positive/negative fixtures, and `.github/workflows/quality.yml`. No app dependency was added. RUST-03 workspace/crate extraction remains deferred by the approved YAGNI decision.
- Verification passed: `cargo fmt --all -- --check`; `cargo check --workspace --locked --offline`; `cargo clippy --workspace --all-targets --locked --offline -- -D warnings`; `cargo test --workspace --locked --offline` (15 passed); `cargo build --release --locked --offline`; architecture validator and positive/negative fixture tests; `git diff --check`.
- `cargo audit --version` is blocked locally because cargo-audit is not installed. The workflow installs/runs it on CI, but hosted CI has not run. No dependency/tool was installed in this workspace.
- Windows release compilation is verified in this environment. GUI visual acceptance, Chrome launch, WSL/VPN/Tinyproxy runtime, credential-manager runtime, and end-to-end proxy behavior were not run. No company profile/credential, live network, firewall, route, certificate, or global proxy action was used. Do not claim VPN protection, fail-closed behavior, kill switch, or complete Chrome traffic capture.
- Next action: run manual UI/Chrome and WSL/VPN acceptance only in a controlled environment with auto-connect and Tinyproxy ownership confirmed; then record that evidence separately from CI checks. Branch protection remains unchanged; if available, require `Quality gates / windows`.

## Update - 2026-12-21 Projects folder shortcut
- User requested that the app's Projects item open the existing `F:\Projects` folder in File Explorer.
- Added a narrow Projects feature port and fixed Windows Explorer launcher using the existing structured process boundary. Wired it through app bootstrap and replaced the disabled Projects sidebar item with a click action. Launch errors are shown through the existing app notice.
- Updated README interface notes. No settings, folder contents, network state, dependencies, or credentials were changed.
- User explicitly directed to skip `git pull --ff-only` after the initial attempt was blocked by denied access to `.git/FETCH_HEAD`; implementation proceeded from the previously observed clean `master` branch aligned with `origin/master`.
- No tests or runtime checks were run. Windows Explorer launch and GUI behavior remain unverified in this session.
- Next: build and manually click Projects on Windows when verification is requested.

## Update - 2026-12-21 Projects folder listing
- User asked for the Projects tab to display folders from `F:\Projects` and clarified that each project should link to both File Explorer and VS Code.
- Projects now loads immediate child directories on tab entry, sorts them by name, and provides per-folder Explorer and VS Code launch buttons plus a refresh action. Folder paths are passed as separate process arguments; VS Code launch uses the `code` command available on PATH.
- Updated README and architecture ownership/structure docs. The displayed names are derived from local directory entries; project contents are not read.
- No tests, formatting, lint, build, or runtime checks were run. GUI listing and Windows launch behavior remain unverified. VS Code launch requires the `code` command to be available.
- Next: run Rust/architecture checks and manually verify the Projects tab on Windows when requested.

## Update - 2026-12-22 Dashboard visual density
- User compared the current Overview screen with a denser dashboard design. The module cards were stretching because their bottom action used a right-aligned layout in the remaining vertical space. Moved each action beside its card content and tightened local spacing; status cards now place their action beside the status and no longer impose the oversized minimum height.
- Made dashboard and app brand titles use the explicit light text color. Kept the existing set of real status cards; System and Work Mode data are not implemented, so no placeholder status was added.
- Changed files for this update: `src/app/ui/components.rs`, `src/app/ui/pages.rs`, and this context entry. Existing Projects changes in `src/app/ui/pages.rs` were preserved.
- `git pull --ff-only` completed and reported `Already up to date.` Architecture validation, `cargo check --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings`, and `cargo test --locked --offline` passed (15 tests). `cargo fmt --check` still reports formatting in pre-existing local Projects code in `src/app/ui/pages.rs` and `src/features/projects.rs`; those unrelated lines were left untouched.
- GUI visual acceptance was not run. No VPN, WSL, Chrome, or network action was started.
- Next: inspect the revised Overview in the Windows app and tune card spacing only if the rendered result still differs from the target.

## Update - 2026-12-22 Slint UI integration
- User approved ADR-0002. It replaces eframe/egui with Slint 1.19.1 and architecture baseline 1.1 records the approved dependency boundary.
- Added Slint build integration (`build.rs`, `ui/app-window.slint`) and replaced the egui lifecycle with `src/app/ui/controller.rs`. Existing Network, Browser, Projects, settings, and credential implementations remain behind their app-facing ports. Network connection setup now runs on a worker thread; the Slint UI timer applies channel events on the UI thread.
- Overview now uses a resizable dark slate/teal layout with a custom frameless title bar, four real status cards, a compact grid linking to implemented VPN, proxy, browser, Projects, and Settings actions, and a recent activity panel backed by the existing VPN log. Unimplemented modules remain absent. Projects folder listing/Explorer/VS Code actions are connected.
- Updated Cargo dependencies and lockfile, architecture policy and fixtures, ADR index, module guidance, README, and root instructions. Removed the eframe UI components/pages/theme after porting their existing workflows.
- Verification passed: `cargo fmt --all -- --check`; `cargo check --locked --offline`; `cargo clippy --all-targets --locked --offline`; `cargo test --locked --offline` (15 passed); `cargo build --release --locked --offline`; `scripts/architecture/check_architecture.ps1`; `tests/architecture/test_architecture.ps1`; `cargo metadata --no-deps --format-version 1`; `git diff --check`.
- No interactive GUI, VPN, WSL, Chrome, or proxy action was started. Windows interactive sizing/rendering and window shutdown remain NOT_VERIFIED. Existing app behavior still requires using Disconnect before closing to guarantee the managed VPN is stopped.
- Next: manually launch with auto-connect disabled and inspect the Overview against the supplied design; then verify navigation, Projects launches, Settings, window resizing, and custom window controls.

## Update - 2026-12-22 App icon integration
- Added the generated shield/network image as `ui/app-icon.png`. Slint now uses it for the window icon and displays it in the custom title bar in place of the text badge.
- Updated the README interface description. No dependencies, VPN behavior, network settings, or app state changed.
- Verification passed: `cargo fmt --all -- --check`, `cargo check --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings`, `scripts/architecture/check_architecture.ps1`, and `git diff --check`.
- `cargo test` and interactive Windows GUI acceptance were not run. The build validates the Slint markup and embedded asset; taskbar rendering remains to be visually checked.
- Next: launch with auto-connect disabled and inspect the custom title bar and Windows taskbar icon.

## Update - 2026-12-22 Icon vertical alignment
- Centered the icon on the cross axis of the custom title-bar `HorizontalLayout` so it sits midway between the bar's top and bottom edges.
- Verification passed: `cargo fmt --all -- --check`, `cargo check --locked --offline`, `cargo clippy --all-targets --locked --offline -- -D warnings`, and `scripts/architecture/check_architecture.ps1`. `git diff --check` passed before this context entry.
- Slint compile emits an existing warning that `padding-top` at `ui/app-window.slint:640` only applies to layout elements. It is unrelated to the icon alignment and was left untouched. Interactive Windows rendering and `cargo test` were not run.
- Next: visually confirm the icon position in the Windows app.
