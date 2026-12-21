# Test Matrix

## Status

All cases below are planned, not executed. Use the actual test runner and record evidence.

## Scenarios

### TEST-01-A — Shell & Dashboard integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-01

**Tasks:** PM-01

**Given:** Approved scope and isolated test environment for shell navigation and dashboard

**When:** 
- Prepare isolated fixture for shell navigation and dashboard.
- simulate unavailable service and verify degraded status.

**Then:** simulate unavailable service and verify degraded status.

### TEST-01-V — Shell & Dashboard visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-01

**Tasks:** PM-01

**Given:** Approved scope and isolated test environment for shell navigation and dashboard

**When:** 
- Open approved Overview target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Overview matches approved layout and visible error recovery without clipping.

### TEST-02-A — Secure Settings integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-02

**Tasks:** PM-02

**Given:** Approved scope and isolated test environment for settings and credential adapter

**When:** 
- Prepare isolated fixture for settings and credential adapter.
- restart and verify settings persist while logs contain no secret.

**Then:** restart and verify settings persist while logs contain no secret.

### TEST-02-V — Secure Settings visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-02

**Tasks:** PM-02

**Given:** Approved scope and isolated test environment for settings and credential adapter

**When:** 
- Open approved Settings target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Settings matches approved layout and visible error recovery without clipping.

### TEST-03-A — VPN lifecycle integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-03

**Tasks:** PM-03

**Given:** Approved scope and isolated test environment for VPN process adapter

**When:** 
- Prepare isolated fixture for VPN process adapter.
- simulate authentication failure and verify no false connected state.

**Then:** simulate authentication failure and verify no false connected state.

### TEST-03-V — VPN lifecycle visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-03

**Tasks:** PM-03

**Given:** Approved scope and isolated test environment for VPN process adapter

**When:** 
- Open approved Network target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Network matches approved layout and visible error recovery without clipping.

### TEST-04-A — Proxy diagnostics integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-04

**Tasks:** PM-04

**Given:** Approved scope and isolated test environment for proxy adapter and health checks

**When:** 
- Prepare isolated fixture for proxy adapter and health checks.
- drop tunnel during request and verify no direct fallback.

**Then:** drop tunnel during request and verify no direct fallback.

### TEST-04-V — Proxy diagnostics visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-04

**Tasks:** PM-04

**Given:** Approved scope and isolated test environment for proxy adapter and health checks

**When:** 
- Open approved Proxy health target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Proxy health matches approved layout and visible error recovery without clipping.

### TEST-05-A — Browser profiles integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-05

**Tasks:** PM-05

**Given:** Approved scope and isolated test environment for browser launcher

**When:** 
- Prepare isolated fixture for browser launcher.
- launch normal and VPN profiles and verify independent routing.

**Then:** launch normal and VPN profiles and verify independent routing.

### TEST-05-V — Browser profiles visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-05

**Tasks:** PM-05

**Given:** Approved scope and isolated test environment for browser launcher

**When:** 
- Open approved Browsers target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Browsers matches approved layout and visible error recovery without clipping.

### TEST-06-A — Project workspace integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-06

**Tasks:** PM-06

**Given:** Approved scope and isolated test environment for project registry

**When:** 
- Prepare isolated fixture for project registry.
- open missing folder and verify actionable error.

**Then:** open missing folder and verify actionable error.

### TEST-06-V — Project workspace visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-06

**Tasks:** PM-06

**Given:** Approved scope and isolated test environment for project registry

**When:** 
- Open approved Projects target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Projects matches approved layout and visible error recovery without clipping.

### TEST-07-A — Command palette integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-07

**Tasks:** PM-07

**Given:** Approved scope and isolated test environment for command registry and palette

**When:** 
- Prepare isolated fixture for command registry and palette.
- search by alias and verify destructive action requires confirmation.

**Then:** search by alias and verify destructive action requires confirmation.

### TEST-07-V — Command palette visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-07

**Tasks:** PM-07

**Given:** Approved scope and isolated test environment for command registry and palette

**When:** 
- Open approved Commands target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Commands matches approved layout and visible error recovery without clipping.

### TEST-08-A — Script runner integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-08

**Tasks:** PM-08

**Given:** Approved scope and isolated test environment for process runner

**When:** 
- Prepare isolated fixture for process runner.
- cancel a long-running fixture and verify child cleanup.

**Then:** cancel a long-running fixture and verify child cleanup.

### TEST-08-V — Script runner visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-08

**Tasks:** PM-08

**Given:** Approved scope and isolated test environment for process runner

**When:** 
- Open approved Scripts target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Scripts matches approved layout and visible error recovery without clipping.

### TEST-09-A — Git manager integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-09

**Tasks:** PM-09

**Given:** Approved scope and isolated test environment for git adapter

**When:** 
- Prepare isolated fixture for git adapter.
- use temporary dirty repository and verify pull is blocked.

**Then:** use temporary dirty repository and verify pull is blocked.

### TEST-09-V — Git manager visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-09

**Tasks:** PM-09

**Given:** Approved scope and isolated test environment for git adapter

**When:** 
- Open approved Git target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Git matches approved layout and visible error recovery without clipping.

### TEST-10-A — System monitor integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-10

**Tasks:** PM-10

**Given:** Approved scope and isolated test environment for system metrics adapter

**When:** 
- Prepare isolated fixture for system metrics adapter.
- stop a fixture process and verify stale port disappears.

**Then:** stop a fixture process and verify stale port disappears.

### TEST-10-V — System monitor visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-10

**Tasks:** PM-10

**Given:** Approved scope and isolated test environment for system metrics adapter

**When:** 
- Open approved System target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** System matches approved layout and visible error recovery without clipping.

### TEST-11-A — Developer toolbox integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-11

**Tasks:** PM-11

**Given:** Approved scope and isolated test environment for local transformation utilities

**When:** 
- Prepare isolated fixture for local transformation utilities.
- submit invalid JSON and verify input preserved and error shown.

**Then:** submit invalid JSON and verify input preserved and error shown.

### TEST-11-V — Developer toolbox visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-11

**Tasks:** PM-11

**Given:** Approved scope and isolated test environment for local transformation utilities

**When:** 
- Open approved Toolbox target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Toolbox matches approved layout and visible error recovery without clipping.

### TEST-12-A — AI agent launcher integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-12

**Tasks:** PM-12

**Given:** Approved scope and isolated test environment for agent process adapters

**When:** 
- Prepare isolated fixture for agent process adapters.
- simulate missing CLI and verify no automatic install.

**Then:** simulate missing CLI and verify no automatic install.

### TEST-12-V — AI agent launcher visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-12

**Tasks:** PM-12

**Given:** Approved scope and isolated test environment for agent process adapters

**When:** 
- Open approved AI Agents target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** AI Agents matches approved layout and visible error recovery without clipping.

### TEST-13-A — Agent context integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-13

**Tasks:** PM-13

**Given:** Approved scope and isolated test environment for session metadata store

**When:** 
- Prepare isolated fixture for session metadata store.
- export synthetic handoff and verify excluded credential fields.

**Then:** export synthetic handoff and verify excluded credential fields.

### TEST-13-V — Agent context visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-13

**Tasks:** PM-13

**Given:** Approved scope and isolated test environment for session metadata store

**When:** 
- Open approved Agent Context target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Agent Context matches approved layout and visible error recovery without clipping.

### TEST-14-A — Automation engine integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-14

**Tasks:** PM-14

**Given:** Approved scope and isolated test environment for workflow scheduler

**When:** 
- Prepare isolated fixture for workflow scheduler.
- fail a middle step and verify downstream steps do not run.

**Then:** fail a middle step and verify downstream steps do not run.

### TEST-14-V — Automation engine visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-14

**Tasks:** PM-14

**Given:** Approved scope and isolated test environment for workflow scheduler

**When:** 
- Open approved Automation target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Automation matches approved layout and visible error recovery without clipping.

### TEST-15-A — Work modes integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-15

**Tasks:** PM-15

**Given:** Approved scope and isolated test environment for workflow presets

**When:** 
- Prepare isolated fixture for workflow presets.
- fail VPN health and verify browser launch is skipped.

**Then:** fail VPN health and verify browser launch is skipped.

### TEST-15-V — Work modes visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-15

**Tasks:** PM-15

**Given:** Approved scope and isolated test environment for workflow presets

**When:** 
- Open approved Work Modes target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Work Modes matches approved layout and visible error recovery without clipping.

### TEST-16-A — Knowledge base integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-16

**Tasks:** PM-16

**Given:** Approved scope and isolated test environment for knowledge storage

**When:** 
- Prepare isolated fixture for knowledge storage.
- save a note and verify search plus script sanitization.

**Then:** save a note and verify search plus script sanitization.

### TEST-16-V — Knowledge base visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-16

**Tasks:** PM-16

**Given:** Approved scope and isolated test environment for knowledge storage

**When:** 
- Open approved Knowledge target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Knowledge matches approved layout and visible error recovery without clipping.

### TEST-17-A — API manager integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-17

**Tasks:** PM-17

**Given:** Approved scope and isolated test environment for HTTP request adapter

**When:** 
- Prepare isolated fixture for HTTP request adapter.
- send to local fixture and verify secret masking and timeout.

**Then:** send to local fixture and verify secret masking and timeout.

### TEST-17-V — API manager visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-17

**Tasks:** PM-17

**Given:** Approved scope and isolated test environment for HTTP request adapter

**When:** 
- Open approved API Requests target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** API Requests matches approved layout and visible error recovery without clipping.

### TEST-18-A — Tasks and calendar integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-18

**Tasks:** PM-18

**Given:** Approved scope and isolated test environment for task store and reminder scheduler

**When:** 
- Prepare isolated fixture for task store and reminder scheduler.
- restart app and verify due reminder is not duplicated.

**Then:** restart app and verify due reminder is not duplicated.

### TEST-18-V — Tasks and calendar visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-18

**Tasks:** PM-18

**Given:** Approved scope and isolated test environment for task store and reminder scheduler

**When:** 
- Open approved Tasks target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Tasks matches approved layout and visible error recovery without clipping.

### TEST-19-A — File manager integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-19

**Tasks:** PM-19

**Given:** Approved scope and isolated test environment for file index and backup adapter

**When:** 
- Prepare isolated fixture for file index and backup adapter.
- test symlink outside root and verify traversal is rejected.

**Then:** test symlink outside root and verify traversal is rejected.

### TEST-19-V — File manager visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-19

**Tasks:** PM-19

**Given:** Approved scope and isolated test environment for file index and backup adapter

**When:** 
- Open approved Files target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Files matches approved layout and visible error recovery without clipping.

### TEST-20-A — Personal finance integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-20

**Tasks:** PM-20

**Given:** Approved scope and isolated test environment for finance ledger

**When:** 
- Prepare isolated fixture for finance ledger.
- verify totals for mixed currencies remain separate.

**Then:** verify totals for mixed currencies remain separate.

### TEST-20-V — Personal finance visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-20

**Tasks:** PM-20

**Given:** Approved scope and isolated test environment for finance ledger

**When:** 
- Open approved Finance target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Finance matches approved layout and visible error recovery without clipping.

### TEST-21-A — Secure vault integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-21

**Tasks:** PM-21

**Given:** Approved scope and isolated test environment for vault reference UI

**When:** 
- Prepare isolated fixture for vault reference UI.
- delete test credential and verify no secret in database or logs.

**Then:** delete test credential and verify no secret in database or logs.

### TEST-21-V — Secure vault visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-21

**Tasks:** PM-21

**Given:** Approved scope and isolated test environment for vault reference UI

**When:** 
- Open approved Vault target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Vault matches approved layout and visible error recovery without clipping.

### TEST-22-A — Release and integration integration

**Type:** integration

**Priority:** P1

**Requirements:** REQ-22

**Tasks:** PM-22

**Given:** Approved scope and isolated test environment for release pipeline and integration tests

**When:** 
- Prepare isolated fixture for release pipeline and integration tests.
- install test build and verify upgrade retains settings without exposing secrets.

**Then:** install test build and verify upgrade retains settings without exposing secrets.

### TEST-22-V — Release and integration visual

**Type:** visual

**Priority:** P1

**Requirements:** REQ-22

**Tasks:** PM-22

**Given:** Approved scope and isolated test environment for release pipeline and integration tests

**When:** 
- Open approved Release checks target at 1440 × 900.
- Compare sidebar, controls and error state with implementation.

**Then:** Release checks matches approved layout and visible error recovery without clipping.


