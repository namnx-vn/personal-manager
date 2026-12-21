# SCR-01 — Overview

## Design status / gate

approved for the bounded PM-01 screenshot integration; all other modules remain gated.

## Specification

PM-01 target: the dashboard screenshot supplied by the user in conversation on 2026-12-18. Show a workspace heading, status cards for existing Company VPN state, existing local proxy checks, and the current Chrome Dev launcher; show a module grid and grouped sidebar. Keep Settings reachable from the top bar and sidebar. Only existing features are actionable. All other proposed modules are disabled and labeled Planned. Do not show illustrative CPU/RAM/storage, service counts, work modes, projects, activity, or internal-network health as live data.

## Assets

User-supplied dashboard screenshot (conversation, 2026-12-18; not stored in the repository). The [earlier static HTML concept](../../original/personal-os/01.html) is not the PM-01 target.

## States

| State | Status | Assets | Notes |
| --- | --- | --- | --- |
| Default dashboard | approved for PM-01 | User-supplied dashboard screenshot (conversation, 2026-12-18) | Static image target; application state is bound only where an existing source is available. |
| Disconnected / unavailable local checks | behavior scoped | Existing VPN state plus `Not checked` or degraded local health summary | Internal network access remains untested. Runtime failure-state acceptance is pending. |

## Dependencies / offline limits

Local shared CSS; static navigation links; no external scripts.

## Task links

[PM-01](../../../tasks/PM-01.md)
