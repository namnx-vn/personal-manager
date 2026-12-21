# Dependencies

## Task graph

| Task | Kind | Priority | Dependencies | Owner | Estimate |
| --- | --- | --- | --- | --- | --- |
| [PM-00](tasks/PM-00.md) — Repository discovery | discovery | P0 | — | Personal Manager maintainer | Re-estimate after audit |
| [PM-01](tasks/PM-01.md) — Shell & Dashboard | foundation | P0 | PM-00 | Personal Manager maintainer | Re-estimate after audit |
| [PM-02](tasks/PM-02.md) — Secure Settings | foundation | P0 | PM-01 | Personal Manager maintainer | Re-estimate after audit |
| [PM-03](tasks/PM-03.md) — VPN lifecycle | feature | P0 | PM-02 | Personal Manager maintainer | Re-estimate after audit |
| [PM-04](tasks/PM-04.md) — Proxy diagnostics | feature | P0 | PM-03 | Personal Manager maintainer | Re-estimate after audit |
| [PM-05](tasks/PM-05.md) — Browser profiles | feature | P0 | PM-04 | Personal Manager maintainer | Re-estimate after audit |
| [PM-06](tasks/PM-06.md) — Project workspace | feature | P0 | PM-02 | Personal Manager maintainer | Re-estimate after audit |
| [PM-07](tasks/PM-07.md) — Command palette | foundation | P1 | PM-01, PM-06 | Personal Manager maintainer | Re-estimate after audit |
| [PM-08](tasks/PM-08.md) — Script runner | foundation | P1 | PM-07 | Personal Manager maintainer | Re-estimate after audit |
| [PM-09](tasks/PM-09.md) — Git manager | feature | P1 | PM-06, PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-10](tasks/PM-10.md) — System monitor | feature | P1 | PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-11](tasks/PM-11.md) — Developer toolbox | feature | P1 | PM-07 | Personal Manager maintainer | Re-estimate after audit |
| [PM-12](tasks/PM-12.md) — AI agent launcher | feature | P1 | PM-06, PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-13](tasks/PM-13.md) — Agent context | feature | P1 | PM-12 | Personal Manager maintainer | Re-estimate after audit |
| [PM-14](tasks/PM-14.md) — Automation engine | foundation | P1 | PM-07, PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-15](tasks/PM-15.md) — Work modes | feature | P1 | PM-04, PM-05, PM-06, PM-14 | Personal Manager maintainer | Re-estimate after audit |
| [PM-16](tasks/PM-16.md) — Knowledge base | feature | P2 | PM-06 | Personal Manager maintainer | Re-estimate after audit |
| [PM-17](tasks/PM-17.md) — API manager | feature | P2 | PM-02, PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-18](tasks/PM-18.md) — Tasks and calendar | feature | P2 | PM-14 | Personal Manager maintainer | Re-estimate after audit |
| [PM-19](tasks/PM-19.md) — File manager | feature | P2 | PM-02, PM-08 | Personal Manager maintainer | Re-estimate after audit |
| [PM-20](tasks/PM-20.md) — Personal finance | feature | P2 | PM-02 | Personal Manager maintainer | Re-estimate after audit |
| [PM-21](tasks/PM-21.md) — Secure vault | feature | P2 | PM-02 | Personal Manager maintainer | Re-estimate after audit |
| [PM-22](tasks/PM-22.md) — Release and integration | integration | P2 | PM-01, PM-02, PM-03, PM-04, PM-05, PM-06, PM-07, PM-08, PM-09, PM-10, PM-11, PM-12, PM-13, PM-14, PM-15, PM-16, PM-17, PM-18, PM-19, PM-20, PM-21 | Personal Manager maintainer | Re-estimate after audit |

## Execution waves

1. PM-00
2. PM-01
3. PM-02
4. PM-03, PM-06, PM-20, PM-21
5. PM-04, PM-07, PM-16
6. PM-05, PM-08, PM-11
7. PM-09, PM-10, PM-12, PM-14, PM-17, PM-19
8. PM-13, PM-15, PM-18
9. PM-22

## Parallel work

Waves are dependency-valid, not permission to edit shared files concurrently. Respect task owners, lock shared-file changes, and verify gates before execution.
