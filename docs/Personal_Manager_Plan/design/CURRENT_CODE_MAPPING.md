# Current code → proposed design mapping

**Status:** Updated after the scoped PM-01 Overview implementation, based on the working tree at HEAD `342e532` plus local edits. The PM-01 screenshot integration is approved by the user's direct request; this is not runtime visual evidence or approval for other screens/modules. The working tree was already dirty before this implementation.

## Shared shell and components

| Current code | Design role | Mapping |
| --- | --- | --- |
| `Page::{Overview, Vpn, ChromeDev, Settings}` and `show_sidebar` (`src/main.rs:58-63,462-542`) | Proposed sidebar navigation | Reuse the shell. Overview, VPN, Browsers and Settings are active; unimplemented entries are disabled and labeled Planned. |
| Existing UI helpers plus `dashboard_status_card` and `dashboard_module_card` (`src/main.rs:283-426`) | Dashboard cards, navigation and status rows | Existing helpers remain in use. New cards bind only existing pages and status sources; future cards have no action. |
| `set_theme` and color constants (`src/main.rs:234-281`) | Dark slate/teal visual language | Existing palette was adjusted toward the supplied screenshot: BG `#0d1217`, sidebar `#131b21`, surface `#192229`, teal `#4adbbf`. |
| `App` state and `eframe::App::update` (`src/main.rs:64-79,972-1039`) | Screen data, status and event updates | Overview reads current VPN state and in-memory local health checks. There are no project/activity snapshots or general command registry. |
| Native window setup (`src/main.rs:1040-1050`) | Proposed desktop shell viewport | Existing native window can host the current shell; the HTML target size is a static concept, not runtime acceptance evidence. |

## Screen crosswalk

Coverage labels describe source presence only: **PARTIAL** means some current UI/service can be reused but the full proposed screen is not implemented; **NEW** means no matching feature component was found. The bounded SCR-01 scope is approved; other concepts remain subject to `DEC-DESIGN` and their listed task gate.

| Screen | Current code mapping | Coverage and gap |
| --- | --- | --- |
| SCR-01 Overview | `show_overview_page`, `show_topbar`, `show_statusbar`, dashboard cards | **PARTIAL.** Overview now maps VPN state, existing VPN/proxy probes, Chrome Dev launch and Settings. Future module cards are inert Planned tiles. No project/activity data or system metrics. Runtime visual and unavailable-service acceptance are NOT_VERIFIED. |
| SCR-02 Settings | `show_settings_page`, `Config`, `path`, `entry`, `App::save` | **PARTIAL.** WSL distro/profile, username, password input, auto-connect, save/delete already exist. No credential-reference display or theme selector; runtime persistence and error-state visuals are unverified. |
| SCR-03 Network | `show_vpn_page`, `App::connect`, `App::stop`, `Event` | **PARTIAL.** Connect/disconnect, status and log exist. No profile list or reconnect action; status is string/log-derived. Do not imply existing sessions are adopted. |
| SCR-04 Proxy health | `App::check`, `health_row`, VPN health rows | **PARTIAL.** Existing checks cover `tun0` IPv4, Tinyproxy service and Windows loopback TCP 8888. No dedicated diagnostics page, DNS/route history, proxy request, internal-route check, or fail-closed enforcement. |
| SCR-05 Browsers | `show_chrome_page`, `App::open_chrome_dev` | **PARTIAL.** One fixed Chrome Dev launcher exists with `--disable-web-security` and `C:\\chrome-dev`. Normal/VPN profiles, profile editing and proxy-route verification are absent. |
| SCR-06 Projects | Shared shell only | **NEW.** No project registry, folder list, repository links or workspace launcher. |
| SCR-07 Commands | Shared shell only | **NEW.** Sidebar navigation is not a command palette; there is no typed command registry, search, recents or keyboard command flow. |
| SCR-08 Scripts | Shared shell and generic process imports only | **NEW.** No approved script catalog, argument form, cancellation or execution-output component. |
| SCR-09 Git | Shared shell only | **NEW.** The application has no Git adapter, repository list, branch status or diff UI. |
| SCR-10 System | `App::check`, `health_row` | **PARTIAL.** Three VPN/proxy checks can inform service status. CPU, RAM, disk, listener ownership and general WSL metrics are absent. |
| SCR-11 Toolbox | Shared shell only | **NEW.** No local transformation tools or result-copy components. |
| SCR-12 AI Agents | Shared shell only | **NEW.** No agent CLI discovery, profiles or session process management. |
| SCR-13 Agent Context | Shared shell only | **NEW.** No handoff, prompt, skill/MCP or session metadata store. |
| SCR-14 Automation | Shared shell only | **NEW.** No workflow model, scheduler, trigger or execution history. |
| SCR-15 Work Modes | Shared shell only | **NEW.** No mode presets or resource lifecycle composition. |
| SCR-16 Knowledge | Shared shell only | **NEW.** No notes, snippets, decisions or search store. |
| SCR-17 API Requests | Child-process stdio is unrelated | **NEW.** No HTTP request adapter, collection/environment model or response viewer. No HTTP endpoint is inferred from WSL process I/O. |
| SCR-18 Tasks | Shared shell only | **NEW.** No local task/reminder model or scheduler. |
| SCR-19 Files | Settings JSON path is not a file-manager feature | **NEW.** No file index, search, preview or backup job UI. |
| SCR-20 Finance | Shared shell only | **NEW.** No transaction or finance data model. |
| SCR-21 Vault | VPN password keyring entry (`entry`) only | **NEW.** The current single VPN credential entry is not a general vault, reference manager or access-history component. |
| SCR-22 Release checks | Build/check commands are external to the app | **NEW.** No in-app module health, regression, backup or release-report screen. |

## Screenshot mapping and implementation gate

- PM-01 uses the dashboard screenshot supplied in conversation on 2026-12-18. The checked-in `design/original/personal-os/01.html` remains a separate static illustrative concept with disabled controls and is not runtime evidence.
- The dashboard does not show fabricated CPU/RAM/storage counts, work modes, recent projects, activity or general service counts. Proxy health summarizes only the existing `tun0`, Tinyproxy and Windows loopback-port checks; internal access is not tested.
- User approval applies only to the PM-01 Overview integration. Future tasks, behaviors, and security/network changes remain gated.

- The HTML files in `design/original/personal-os/` are static concepts at a 1440×900 target. They contain no runtime data or scripts; observed actions are disabled. Treat them as visual proposals.
- Failure/unavailable variants for other screens remain subject to their dossier gates. SCR-01 uses the scoped local-check degraded copy; runtime acceptance is pending.
- This map does not approve module scope, new data models, process permissions, or networking behavior. Keep the current Rust/eframe stack and existing VPN/Chrome behavior until the relevant task and design are approved.
- Source mapping does not verify visual fidelity, Windows build/runtime, Chrome launch, VPN health, or end-to-end proxy routing.

## References

- [Design index](../DESIGN_INDEX.md)
- [Design traceability](../DESIGN_TRACEABILITY.md)
- [Repository source anchors](../SOURCES.md)
- [Screen specifications and HTML mockups](../SCREEN_INDEX.md)
