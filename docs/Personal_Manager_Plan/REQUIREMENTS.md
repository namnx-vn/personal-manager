# Requirements

## Requirement inventory

### REQ-01 — Shell & Dashboard

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** aggregate service snapshots without blocking UI

**current:** Source inspected: Page and sidebar expose VPN, Chrome Dev and Settings with shared egui helpers; no Overview/Dashboard or aggregate service snapshots. Runtime behavior not exercised.

**classification:** BLOCKED

**priority:** P0

**acceptance:** simulate unavailable service and verify degraded status

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-02 — Secure Settings

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** validate configuration and use OS credential storage, never plaintext

**current:** Source inspected: Config persists distro/profile/username/auto as JSON; keyring stores the VPN password. Save/connect zeroize password buffers, while the WSL script uses a temporary auth file. Runtime persistence and log redaction were not tested.

**classification:** BLOCKED

**priority:** P0

**acceptance:** restart and verify settings persist while logs contain no secret

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-03 — VPN lifecycle

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** own only spawned OpenVPN process, reconcile tunnel and process state

**current:** Source inspected: App::connect starts the managed WSL script and parses OpenVPN output into string state; stop invokes stop.sh. Existing sessions are not adopted. Process/runtime behavior was not exercised.

**classification:** BLOCKED

**priority:** P0

**acceptance:** simulate authentication failure and verify no false connected state

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-04 — Proxy diagnostics

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** verify loopback listener, proxy request and approved internal route; fail closed on tunnel loss

**current:** Source inspected: checks tun0 IPv4, Tinyproxy service and Windows loopback port 8888. Tinyproxy starts before tunnel readiness; there is no internal route/request probe or fail-closed enforcement. Runtime behavior was not exercised.

**classification:** BLOCKED

**priority:** P0

**acceptance:** drop tunnel during request and verify no direct fallback

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-05 — Browser profiles

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** isolate user data directories and proxy flags; restrict debug endpoint to loopback

**current:** Source inspected: one hard-coded Chrome Dev executable/profile is launched with --disable-web-security. No normal/VPN profile registry, proxy flags or route verification exists. Launch was not tested.

**classification:** BLOCKED

**priority:** P0

**acceptance:** launch normal and VPN profiles and verify independent routing

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-06 — Project workspace

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** validate local paths and launch approved tools without shell interpolation

**current:** UNKNOWN — source audit required for project registry

**classification:** BLOCKED

**priority:** P0

**acceptance:** open missing folder and verify actionable error

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-07 — Command palette

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** register typed commands with permission checks and keyboard navigation

**current:** UNKNOWN — source audit required for command registry and palette

**classification:** BLOCKED

**priority:** P1

**acceptance:** search by alias and verify destructive action requires confirmation

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-08 — Script runner

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** execute approved scripts with argument arrays, timeout and redacted output

**current:** UNKNOWN — source audit required for process runner

**classification:** BLOCKED

**priority:** P1

**acceptance:** cancel a long-running fixture and verify child cleanup

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-09 — Git manager

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** read status without modifying files; gate pull on dirty tree and explicit confirmation

**current:** UNKNOWN — source audit required for git adapter

**classification:** BLOCKED

**priority:** P1

**acceptance:** use temporary dirty repository and verify pull is blocked

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-10 — System monitor

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** sample bounded resource metrics and map listeners to process identity

**current:** UNKNOWN — source audit required for system metrics adapter

**classification:** BLOCKED

**priority:** P1

**acceptance:** stop a fixture process and verify stale port disappears

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-11 — Developer toolbox

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** perform transformations locally with size limits; JWT decoding is not verification

**current:** UNKNOWN — source audit required for local transformation utilities

**classification:** BLOCKED

**priority:** P1

**acceptance:** submit invalid JSON and verify input preserved and error shown

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-12 — AI agent launcher

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** discover installed CLI and launch in approved project directory with explicit permissions

**current:** UNKNOWN — source audit required for agent process adapters

**classification:** BLOCKED

**priority:** P1

**acceptance:** simulate missing CLI and verify no automatic install

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-13 — Agent context

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** store durable summaries locally, exclude secrets and require approval for external transfer

**current:** UNKNOWN — source audit required for session metadata store

**classification:** BLOCKED

**priority:** P1

**acceptance:** export synthetic handoff and verify excluded credential fields

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-14 — Automation engine

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** execute typed command DAG with timeouts, dependency failures and cancellation

**current:** UNKNOWN — source audit required for workflow scheduler

**classification:** BLOCKED

**priority:** P1

**acceptance:** fail a middle step and verify downstream steps do not run

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-15 — Work modes

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** compose approved commands and compensate only resources created by the run

**current:** UNKNOWN — source audit required for workflow presets

**classification:** BLOCKED

**priority:** P1

**acceptance:** fail VPN health and verify browser launch is skipped

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-16 — Knowledge base

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** store local Markdown with safe preview and indexed search

**current:** UNKNOWN — source audit required for knowledge storage

**classification:** BLOCKED

**priority:** P2

**acceptance:** save a note and verify search plus script sanitization

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-17 — API manager

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** validate destination and method, mask auth headers and separate environments

**current:** UNKNOWN — source audit required for HTTP request adapter

**classification:** BLOCKED

**priority:** P2

**acceptance:** send to local fixture and verify secret masking and timeout

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-18 — Tasks and calendar

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** persist local tasks and reminders with timezone-aware scheduling

**current:** UNKNOWN — source audit required for task store and reminder scheduler

**classification:** BLOCKED

**priority:** P2

**acceptance:** restart app and verify due reminder is not duplicated

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-19 — File manager

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** scope search to approved roots and preview writes before backup

**current:** UNKNOWN — source audit required for file index and backup adapter

**classification:** BLOCKED

**priority:** P2

**acceptance:** test symlink outside root and verify traversal is rejected

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-20 — Personal finance

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** store manual entries in integer minor units with currency and local-only export

**current:** UNKNOWN — source audit required for finance ledger

**classification:** BLOCKED

**priority:** P2

**acceptance:** verify totals for mixed currencies remain separate

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-21 — Secure vault

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** use OS-backed secret storage and restrict access to authorized commands

**current:** UNKNOWN — source audit required for vault reference UI

**classification:** BLOCKED

**priority:** P2

**acceptance:** delete test credential and verify no secret in database or logs

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN

### REQ-22 — Release and integration

**old:** Existing behavior only observed for Settings/VPN/Chrome; other features not established.

**new:** verify packaging, migration, recovery and cross-module permission boundaries

**current:** UNKNOWN — source audit required for release pipeline and integration tests

**classification:** BLOCKED

**priority:** P2

**acceptance:** install test build and verify upgrade retains settings without exposing secrets

**Sources:** SRC-USER, SRC-REPO, SRC-DESIGN

**Decisions:** DEC-SOURCE, DEC-DESIGN


