# Master Implementation Plan

## Objective

Mở rộng desktop app local-first thành workspace cá nhân theo từng module, giữ chức năng VPN và Chrome hiện tại.

## Scope

- 14 module đã đề xuất, chia thành 22 work packets và discovery.

## Out of scope

- Cloud sync, tự động push/deploy, giao dịch ngân hàng, thay runtime khi chưa duyệt.

## Baseline

Static source audit completed for the local checkout at HEAD `342e532` (pre-existing working-tree edits remain). The audited app is a Rust 2021/eframe 0.31 native binary with VPN, Chrome Dev and Settings pages, JSON settings, Windows Credential Manager, WSL OpenVPN/Tinyproxy scripts and one Chrome Dev launcher. The working tree now includes the scoped PM-01 Overview. Format/check/clippy pass; GUI visual acceptance, release build/runtime, Chrome launch, and end-to-end VPN/proxy behavior remain NOT_VERIFIED.

## Architecture / strategy

Keep the current Rust/eframe stack. Current architecture is a single binary in `src/main.rs`, with JSON settings, keyring credentials, WSL child-process stdio and in-process `mpsc` events. A module registry, typed command boundary and additional local data stores are proposals only; none exists in source or is approved.

## Constraints

- Local-first; không ghi secret vào log, không mở proxy ra LAN, không tự cài dependency.

## Tasks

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

## Deliverables

- Canonical spec, task packets, static HTML concepts, traceability và test matrix.

## Effort

Chưa ước lượng / TBD

Basis: Ước lượng sau audit và chốt phạm vi từng phase.

Exclusions: Chưa tính tích hợp API bên ngoài.

## Readiness / release gate

PROVISIONAL — source, design approval và security gates chưa đóng.

Scoped override on 2026-12-18: the user approved the supplied screenshot integration for PM-01 Overview only. PM-01 runtime acceptance remains pending; this does not change the initial gates for PM-02 and later tasks.

## Risk / readiness / parent

| Task | Level | Current readiness | Parent |
| --- | --- | --- | --- |
| PM-00 | L2 | DISCOVERY_ONLY | N/A |
| PM-01 | L2 | SCOPED_APPROVAL; runtime acceptance pending | N/A |
| PM-02 | L3 | BLOCKED_TECH | N/A |
| PM-03 | L3 | BLOCKED_TECH | N/A |
| PM-04 | L3 | BLOCKED_TECH | N/A |
| PM-05 | L2 | BLOCKED_TECH | N/A |
| PM-06 | L2 | BLOCKED_TECH | N/A |
| PM-07 | L2 | BLOCKED_TECH | N/A |
| PM-08 | L3 | BLOCKED_TECH | N/A |
| PM-09 | L2 | BLOCKED_TECH | N/A |
| PM-10 | L2 | BLOCKED_TECH | N/A |
| PM-11 | L2 | BLOCKED_TECH | N/A |
| PM-12 | L3 | BLOCKED_TECH | N/A |
| PM-13 | L3 | BLOCKED_TECH | N/A |
| PM-14 | L3 | BLOCKED_TECH | N/A |
| PM-15 | L3 | BLOCKED_TECH | N/A |
| PM-16 | L2 | BLOCKED_TECH | N/A |
| PM-17 | L2 | BLOCKED_TECH | N/A |
| PM-18 | L2 | BLOCKED_TECH | N/A |
| PM-19 | L3 | BLOCKED_TECH | N/A |
| PM-20 | L2 | BLOCKED_TECH | N/A |
| PM-21 | L3 | BLOCKED_TECH | N/A |
| PM-22 | L3 | BLOCKED_TECH | N/A |
