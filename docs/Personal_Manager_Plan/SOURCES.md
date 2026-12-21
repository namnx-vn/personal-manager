# Sources & Evidence

## Inventory

| ID | Kind | Locator | Version | Status | Notes |
| --- | --- | --- | --- | --- | --- |
| SRC-USER | user-requirement | Conversation: Personal Manager concept, plan and scoped Overview screenshot integration request | 2026-12-18 | verified | User directly approved PM-01 Overview integration only; other modules remain gated. |
| SRC-BASE | design | User screenshot Personal Manager Settings in conversation | 2026-12-18 | snapshot | Quan sát UI tĩnh; không đóng gói ảnh có thông tin cá nhân. |
| SRC-REPO | repository | F:/out/personal-manager (plan files currently under docs/Personal_Manager_Plan/) | 342e532f2e9242a9336e7deed623cbfa08796349c576be946fe73eec556b4fea | verified | Static PM-01 source audit; pre-existing tracked edits and untracked docs preserved. After scoped edits, fmt/check/clippy pass; GUI/runtime/tests were not run. |
| SRC-DESIGN | design | Generated static HTML concepts in design/original/personal-os | 0.1 | proposed | Thiết kế mới, không phải screenshot runtime. |

## Source anchors

| ID | Source | Path | Symbol | Location | Status | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| ANCHOR-001 | SRC-REPO | Cargo.toml | [package], [dependencies] | Cargo.toml:1-9 | verified | Rust 2021; eframe 0.31; keyring 3 windows-native; serde, serde_json, zeroize. |
| ANCHOR-002 | SRC-REPO | src/main.rs | Config, path, entry, App::save | src/main.rs:17-40,64-120 | verified | JSON settings and Windows Credential Manager adapter; password is not a Config field. |
| ANCHOR-003 | SRC-REPO | src/main.rs | wsl, Event, App::connect, App::stop | src/main.rs:41-79,123-176,203-224 | verified | WSL root subprocess, child stdio and in-process mpsc events; runtime not exercised. |
| ANCHOR-004 | SRC-REPO | src/main.rs | App::check, App::show_vpn_page | src/main.rs:177-200,759-841 | verified | Checks tun0 IPv4, Tinyproxy service and loopback TCP 8888; no internal route probe. |
| ANCHOR-005 | SRC-REPO | start.sh | credential lifecycle, OpenVPN/Tinyproxy start | start.sh:1-29 | verified | Temporary auth file cleanup; Tinyproxy starts before tunnel readiness; no kill switch. |
| ANCHOR-006 | SRC-REPO | src/main.rs | App::open_chrome_dev, App::show_chrome_page | src/main.rs:225-242,850-894 | verified | Fixed Chrome Dev launcher with --disable-web-security; no profile registry or proxy verification. |
| ANCHOR-007 | SRC-REPO | src/main.rs | Page, set_theme, UI helpers, page renderers, eframe::App::update, main | src/main.rs:58-79,248-426,427-1050 | verified | Overview, VPN, Chrome Dev and Settings now exist in the working tree; future tiles have no implementation or feature registry. |
| ANCHOR-008 | SRC-REPO | stop.sh | managed OpenVPN PID stop | stop.sh:1-7 | verified | Checks PID syntax and /proc/<pid>/comm before TERM. |

## Attachments

| Path | Purpose | Source |
| --- | --- | --- |
| design/original/personal-os/01.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/02.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/03.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/04.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/05.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/06.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/07.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/08.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/09.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/10.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/11.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/12.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/13.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/14.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/15.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/16.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/17.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/18.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/19.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/20.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/21.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/22.html | Proposed UI concept asset | SRC-DESIGN |
| design/original/personal-os/style.css | Proposed UI concept asset | SRC-DESIGN |
