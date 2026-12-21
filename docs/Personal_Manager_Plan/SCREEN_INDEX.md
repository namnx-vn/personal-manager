# Screen & UI Specification

## Applicability

22 proposed screens. PM-01 Overview screenshot integration is approved in scope; runtime acceptance is pending. Other screens and their failure states remain gated.

## Screens

### SCR-01 — Overview

**Sources:** SRC-DESIGN

**Requirements:** REQ-01

**roles:** 
- Local authorized user

**layout:** 
- Dark workspace shell with grouped sidebar, current VPN/proxy/Chrome status cards, module grid and footer

**controls:** 
- Action: Open VPN details, proxy diagnostics in the VPN page, Chrome Dev, and Settings
- Disabled: command search and proposed modules without current implementation

**states:** 
- Overview: current app-managed VPN state and local proxy checks; future modules are labeled Planned.
- Overview: unknown checks show Not checked; failed local checks degrade the summary. Internal network access remains untested.

**interactions:** 
- Read existing in-memory state without starting new network checks; use existing VPN page and Chrome launcher.

### SCR-02 — Settings

**Sources:** SRC-DESIGN

**Requirements:** REQ-02

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: WSL profile, Credential reference, Theme, Auto connect

**controls:** 
- Action: Save settings
- Action: Delete saved password

**states:** 
- Settings: default concept with WSL profile, Credential reference, Theme, Auto connect.
- Settings: failure or unavailable state with actionable recovery.

**interactions:** 
- validate configuration and use OS credential storage, never plaintext

### SCR-03 — Network

**Sources:** SRC-DESIGN

**Requirements:** REQ-03

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: VPN profiles, Tunnel status, Connection log

**controls:** 
- Action: Connect
- Action: Disconnect
- Action: Reconnect

**states:** 
- Network: default concept with VPN profiles, Tunnel status, Connection log.
- Network: failure or unavailable state with actionable recovery.

**interactions:** 
- own only spawned OpenVPN process, reconcile tunnel and process state

### SCR-04 — Proxy health

**Sources:** SRC-DESIGN

**Requirements:** REQ-04

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Local port, DNS, Tunnel route, Health history

**controls:** 
- Action: Run diagnostics
- Action: Restart proxy

**states:** 
- Proxy health: default concept with Local port, DNS, Tunnel route, Health history.
- Proxy health: failure or unavailable state with actionable recovery.

**interactions:** 
- verify loopback listener, proxy request and approved internal route; fail closed on tunnel loss

### SCR-05 — Browsers

**Sources:** SRC-DESIGN

**Requirements:** REQ-05

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Normal profile, Dev profile, VPN profile

**controls:** 
- Action: Launch
- Action: Edit profile

**states:** 
- Browsers: default concept with Normal profile, Dev profile, VPN profile.
- Browsers: failure or unavailable state with actionable recovery.

**interactions:** 
- isolate user data directories and proxy flags; restrict debug endpoint to loopback

### SCR-06 — Projects

**Sources:** SRC-DESIGN

**Requirements:** REQ-06

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Project folders, Repository links, Environment links

**controls:** 
- Action: Add project
- Action: Open workspace

**states:** 
- Projects: default concept with Project folders, Repository links, Environment links.
- Projects: failure or unavailable state with actionable recovery.

**interactions:** 
- validate local paths and launch approved tools without shell interpolation

### SCR-07 — Commands

**Sources:** SRC-DESIGN

**Requirements:** REQ-07

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Search commands, Recent commands, Keyboard shortcuts

**controls:** 
- Action: Search
- Action: Run command

**states:** 
- Commands: default concept with Search commands, Recent commands, Keyboard shortcuts.
- Commands: failure or unavailable state with actionable recovery.

**interactions:** 
- register typed commands with permission checks and keyboard navigation

### SCR-08 — Scripts

**Sources:** SRC-DESIGN

**Requirements:** REQ-08

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Script catalog, Arguments, Execution output

**controls:** 
- Action: Run script
- Action: Cancel

**states:** 
- Scripts: default concept with Script catalog, Arguments, Execution output.
- Scripts: failure or unavailable state with actionable recovery.

**interactions:** 
- execute approved scripts with argument arrays, timeout and redacted output

### SCR-09 — Git

**Sources:** SRC-DESIGN

**Requirements:** REQ-09

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Repositories, Branch status, Working tree

**controls:** 
- Action: Fetch
- Action: View diff
- Action: Pull

**states:** 
- Git: default concept with Repositories, Branch status, Working tree.
- Git: failure or unavailable state with actionable recovery.

**interactions:** 
- read status without modifying files; gate pull on dirty tree and explicit confirmation

### SCR-10 — System

**Sources:** SRC-DESIGN

**Requirements:** REQ-10

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: CPU and RAM, Disk, Ports, WSL services

**controls:** 
- Action: Refresh
- Action: Inspect port

**states:** 
- System: default concept with CPU and RAM, Disk, Ports, WSL services.
- System: failure or unavailable state with actionable recovery.

**interactions:** 
- sample bounded resource metrics and map listeners to process identity

### SCR-11 — Toolbox

**Sources:** SRC-DESIGN

**Requirements:** REQ-11

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: JSON formatter, Base64, JWT decoder, UUID, Regex, Hash, Diff

**controls:** 
- Action: Transform
- Action: Copy result

**states:** 
- Toolbox: default concept with JSON formatter, Base64, JWT decoder, UUID, Regex, Hash, Diff.
- Toolbox: failure or unavailable state with actionable recovery.

**interactions:** 
- perform transformations locally with size limits; JWT decoding is not verification

### SCR-12 — AI Agents

**Sources:** SRC-DESIGN

**Requirements:** REQ-12

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Agent profiles, CLI availability, Active sessions

**controls:** 
- Action: Launch agent
- Action: Stop session

**states:** 
- AI Agents: default concept with Agent profiles, CLI availability, Active sessions.
- AI Agents: failure or unavailable state with actionable recovery.

**interactions:** 
- discover installed CLI and launch in approved project directory with explicit permissions

### SCR-13 — Agent Context

**Sources:** SRC-DESIGN

**Requirements:** REQ-13

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Session metadata, Handoffs, Prompt library, Skills and MCP

**controls:** 
- Action: Create handoff
- Action: Export context

**states:** 
- Agent Context: default concept with Session metadata, Handoffs, Prompt library, Skills and MCP.
- Agent Context: failure or unavailable state with actionable recovery.

**interactions:** 
- store durable summaries locally, exclude secrets and require approval for external transfer

### SCR-14 — Automation

**Sources:** SRC-DESIGN

**Requirements:** REQ-14

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Workflows, Triggers, Execution history

**controls:** 
- Action: Run workflow
- Action: Cancel run

**states:** 
- Automation: default concept with Workflows, Triggers, Execution history.
- Automation: failure or unavailable state with actionable recovery.

**interactions:** 
- execute typed command DAG with timeouts, dependency failures and cancellation

### SCR-15 — Work Modes

**Sources:** SRC-DESIGN

**Requirements:** REQ-15

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Work mode, Development mode, AI coding mode, End work

**controls:** 
- Action: Start mode
- Action: Stop mode

**states:** 
- Work Modes: default concept with Work mode, Development mode, AI coding mode, End work.
- Work Modes: failure or unavailable state with actionable recovery.

**interactions:** 
- compose approved commands and compensate only resources created by the run

### SCR-16 — Knowledge

**Sources:** SRC-DESIGN

**Requirements:** REQ-16

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Notes, Snippets, Decision records, Search

**controls:** 
- Action: New note
- Action: Save note

**states:** 
- Knowledge: default concept with Notes, Snippets, Decision records, Search.
- Knowledge: failure or unavailable state with actionable recovery.

**interactions:** 
- store local Markdown with safe preview and indexed search

### SCR-17 — API Requests

**Sources:** SRC-DESIGN

**Requirements:** REQ-17

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Collections, Environment variables, Request and response

**controls:** 
- Action: Send request
- Action: Save request

**states:** 
- API Requests: default concept with Collections, Environment variables, Request and response.
- API Requests: failure or unavailable state with actionable recovery.

**interactions:** 
- validate destination and method, mask auth headers and separate environments

### SCR-18 — Tasks

**Sources:** SRC-DESIGN

**Requirements:** REQ-18

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Today, Upcoming, Reminders

**controls:** 
- Action: Add task
- Action: Complete task

**states:** 
- Tasks: default concept with Today, Upcoming, Reminders.
- Tasks: failure or unavailable state with actionable recovery.

**interactions:** 
- persist local tasks and reminders with timezone-aware scheduling

### SCR-19 — Files

**Sources:** SRC-DESIGN

**Requirements:** REQ-19

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Pinned folders, Search, Backup jobs

**controls:** 
- Action: Find files
- Action: Preview backup

**states:** 
- Files: default concept with Pinned folders, Search, Backup jobs.
- Files: failure or unavailable state with actionable recovery.

**interactions:** 
- scope search to approved roots and preview writes before backup

### SCR-20 — Finance

**Sources:** SRC-DESIGN

**Requirements:** REQ-20

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Transactions, Subscriptions, Monthly totals

**controls:** 
- Action: Add transaction
- Action: Export CSV

**states:** 
- Finance: default concept with Transactions, Subscriptions, Monthly totals.
- Finance: failure or unavailable state with actionable recovery.

**interactions:** 
- store manual entries in integer minor units with currency and local-only export

### SCR-21 — Vault

**Sources:** SRC-DESIGN

**Requirements:** REQ-21

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Credential references, Access history

**controls:** 
- Action: Add reference
- Action: Remove reference

**states:** 
- Vault: default concept with Credential references, Access history.
- Vault: failure or unavailable state with actionable recovery.

**interactions:** 
- use OS-backed secret storage and restrict access to authorized commands

### SCR-22 — Release checks

**Sources:** SRC-DESIGN

**Requirements:** REQ-22

**roles:** 
- Local authorized user

**layout:** 
- Sidebar and main content: Module health, Regression results, Backup status

**controls:** 
- Action: Run checks
- Action: Export report

**states:** 
- Release checks: default concept with Module health, Regression results, Backup status.
- Release checks: failure or unavailable state with actionable recovery.

**interactions:** 
- verify packaging, migration, recovery and cross-module permission boundaries



## Screen delta / provenance

### SCR-01

**navigation:** Sidebar → Overview

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Overview with System status, Quick actions, Recent projects, Activity

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-02

**navigation:** Sidebar → Settings

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Settings with WSL profile, Credential reference, Theme, Auto connect

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-03

**navigation:** Sidebar → Network

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Network with VPN profiles, Tunnel status, Connection log

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-04

**navigation:** Sidebar → Proxy health

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Proxy health with Local port, DNS, Tunnel route, Health history

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-05

**navigation:** Sidebar → Browsers

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Browsers with Normal profile, Dev profile, VPN profile

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-06

**navigation:** Sidebar → Projects

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Projects with Project folders, Repository links, Environment links

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-07

**navigation:** Sidebar → Commands

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Commands with Search commands, Recent commands, Keyboard shortcuts

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-08

**navigation:** Sidebar → Scripts

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Scripts with Script catalog, Arguments, Execution output

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-09

**navigation:** Sidebar → Git

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Git with Repositories, Branch status, Working tree

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-10

**navigation:** Sidebar → System

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed System with CPU and RAM, Disk, Ports, WSL services

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-11

**navigation:** Sidebar → Toolbox

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Toolbox with JSON formatter, Base64, JWT decoder, UUID, Regex, Hash, Diff

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-12

**navigation:** Sidebar → AI Agents

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed AI Agents with Agent profiles, CLI availability, Active sessions

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-13

**navigation:** Sidebar → Agent Context

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Agent Context with Session metadata, Handoffs, Prompt library, Skills and MCP

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-14

**navigation:** Sidebar → Automation

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Automation with Workflows, Triggers, Execution history

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-15

**navigation:** Sidebar → Work Modes

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Work Modes with Work mode, Development mode, AI coding mode, End work

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-16

**navigation:** Sidebar → Knowledge

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Knowledge with Notes, Snippets, Decision records, Search

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-17

**navigation:** Sidebar → API Requests

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed API Requests with Collections, Environment variables, Request and response

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-18

**navigation:** Sidebar → Tasks

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Tasks with Today, Upcoming, Reminders

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-19

**navigation:** Sidebar → Files

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Files with Pinned folders, Search, Backup jobs

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-20

**navigation:** Sidebar → Finance

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Finance with Transactions, Subscriptions, Monthly totals

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-21

**navigation:** Sidebar → Vault

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Vault with Credential references, Access history

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A

### SCR-22

**navigation:** Sidebar → Release checks

**baseline:** NOT_VERIFIED — current screen source unavailable.

**target_delta:** Proposed Release checks with Module health, Regression results, Backup status

**design_gate:** DEC-DESIGN: approve concept and failure state.

**asset_path:** N/A


## Design assets

[Detailed design index](DESIGN_INDEX.md) and [traceability](DESIGN_TRACEABILITY.md).
