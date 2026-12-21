# Execution Rules

## Reuse-first

Audit actual source; classify REUSE / EXTEND / REFACTOR_MINIMAL / NEW / BLOCKED. Verify behavior before VERIFIED_REUSE. Do not rewrite or add parallel abstractions without justification.

## Checkpoints

Each task: .1 Audit & Contract → .2 Implementation → .3 Verification & Evidence. Resolve dependencies and decision gates. Record actual commands/results, files and remaining risks. Do not treat a planned test as executed.

## Integration and privacy

Backend/host remains authoritative where applicable; never fabricate routes or permissions. Mock dev/test only. No secret/PII, no production mock fallback, no commit/push/deploy or external upload without authorization. No application code edits during planning.

## Project constraints

- Local-first; không ghi secret vào log, không mở proxy ra LAN, không tự cài dependency.

## Authoritative execution profile

### Current scope override

**mode:** other

**approval:** Chỉ lập plan; owner duyệt design và từng L3 trước implementation.

**scoped override — 2026-12-18:** The user later explicitly requested integrating the current code into the supplied Overview screenshot. This supersedes the plan-only approval for PM-01 Overview shell/dashboard only. PM-01 runtime acceptance is still pending; PM-02 and all other implementation remain unapproved.

**production_gate:** Không release khi chưa kiểm tra credential, proxy fail-closed và regression.

**graph_snapshot:** NOT_VERIFIED — không có graph Personal Manager.

**design_policy:** HTML concept proposed; duyệt từng screen và state.

**mock_policy:** Synthetic fixtures chỉ test.

**rollback:** Revert từng task, giữ user diff và backup cấu hình.


L1: minimal change + focused test. L2: contract, permissions, integration. L3: explicit approval, transition/transaction, race and rollback tests. Discovery never writes application code. Mock evidence cannot establish actual server enforcement or production readiness. Preserve existing shell outside approved delta; never assume a graph anchor is an approved write scope.

## Design gate

Do not implement unresolved states as approved requirements. Inspect linked originals, compare SRS/source, reuse existing components; never execute untrusted prototype scripts or copy mockup runtime into production.
