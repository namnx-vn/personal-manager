# Integration / regression

## Entry gate

Không release khi chưa kiểm tra credential, proxy fail-closed và regression.

## Test inventory

| Test | Tasks | Expected |
| --- | --- | --- |
| TEST-01-A | PM-01 | simulate unavailable service and verify degraded status. |
| TEST-01-V | PM-01 | Overview matches approved layout and visible error recovery without clipping. |
| TEST-02-A | PM-02 | restart and verify settings persist while logs contain no secret. |
| TEST-02-V | PM-02 | Settings matches approved layout and visible error recovery without clipping. |
| TEST-03-A | PM-03 | simulate authentication failure and verify no false connected state. |
| TEST-03-V | PM-03 | Network matches approved layout and visible error recovery without clipping. |
| TEST-04-A | PM-04 | drop tunnel during request and verify no direct fallback. |
| TEST-04-V | PM-04 | Proxy health matches approved layout and visible error recovery without clipping. |
| TEST-05-A | PM-05 | launch normal and VPN profiles and verify independent routing. |
| TEST-05-V | PM-05 | Browsers matches approved layout and visible error recovery without clipping. |
| TEST-06-A | PM-06 | open missing folder and verify actionable error. |
| TEST-06-V | PM-06 | Projects matches approved layout and visible error recovery without clipping. |
| TEST-07-A | PM-07 | search by alias and verify destructive action requires confirmation. |
| TEST-07-V | PM-07 | Commands matches approved layout and visible error recovery without clipping. |
| TEST-08-A | PM-08 | cancel a long-running fixture and verify child cleanup. |
| TEST-08-V | PM-08 | Scripts matches approved layout and visible error recovery without clipping. |
| TEST-09-A | PM-09 | use temporary dirty repository and verify pull is blocked. |
| TEST-09-V | PM-09 | Git matches approved layout and visible error recovery without clipping. |
| TEST-10-A | PM-10 | stop a fixture process and verify stale port disappears. |
| TEST-10-V | PM-10 | System matches approved layout and visible error recovery without clipping. |
| TEST-11-A | PM-11 | submit invalid JSON and verify input preserved and error shown. |
| TEST-11-V | PM-11 | Toolbox matches approved layout and visible error recovery without clipping. |
| TEST-12-A | PM-12 | simulate missing CLI and verify no automatic install. |
| TEST-12-V | PM-12 | AI Agents matches approved layout and visible error recovery without clipping. |
| TEST-13-A | PM-13 | export synthetic handoff and verify excluded credential fields. |
| TEST-13-V | PM-13 | Agent Context matches approved layout and visible error recovery without clipping. |
| TEST-14-A | PM-14 | fail a middle step and verify downstream steps do not run. |
| TEST-14-V | PM-14 | Automation matches approved layout and visible error recovery without clipping. |
| TEST-15-A | PM-15 | fail VPN health and verify browser launch is skipped. |
| TEST-15-V | PM-15 | Work Modes matches approved layout and visible error recovery without clipping. |
| TEST-16-A | PM-16 | save a note and verify search plus script sanitization. |
| TEST-16-V | PM-16 | Knowledge matches approved layout and visible error recovery without clipping. |
| TEST-17-A | PM-17 | send to local fixture and verify secret masking and timeout. |
| TEST-17-V | PM-17 | API Requests matches approved layout and visible error recovery without clipping. |
| TEST-18-A | PM-18 | restart app and verify due reminder is not duplicated. |
| TEST-18-V | PM-18 | Tasks matches approved layout and visible error recovery without clipping. |
| TEST-19-A | PM-19 | test symlink outside root and verify traversal is rejected. |
| TEST-19-V | PM-19 | Files matches approved layout and visible error recovery without clipping. |
| TEST-20-A | PM-20 | verify totals for mixed currencies remain separate. |
| TEST-20-V | PM-20 | Finance matches approved layout and visible error recovery without clipping. |
| TEST-21-A | PM-21 | delete test credential and verify no secret in database or logs. |
| TEST-21-V | PM-21 | Vault matches approved layout and visible error recovery without clipping. |
| TEST-22-A | PM-22 | install test build and verify upgrade retains settings without exposing secrets. |
| TEST-22-V | PM-22 | Release checks matches approved layout and visible error recovery without clipping. |

## Evidence

All tests planned; run actual stack commands after discovery. Capture before/after same role and viewport, review diff, check unchanged flows and production isolation; no deployment.

## Rollback

Revert từng task, giữ user diff và backup cấu hình.
