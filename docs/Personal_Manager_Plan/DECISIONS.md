# Decisions

## Decision log

### DEC-SOURCE — Repository and runtime

**status:** partially resolved — PM-01 source audit only

**owner:** User / maintainer

**context:** The local checkout and current stack were statically audited at HEAD 342e532. PM-01 source anchors and absent test/message infrastructure were verified; runtime and acceptance behavior were not executed.

**options:** Preserve the existing Rust 2021/eframe 0.31 stack per repository instructions. Approve any additional architecture or dependency separately.

**resolution:** Current stack and source anchors are recorded in SRC-REPO and ANCHOR-001–ANCHOR-008 and PM-01. The bounded Overview edit reuses current state and behavior. The proposed module registry, typed command boundary, additional data stores, and all later module work remain unapproved.

**gate:** The required pre-edit `git pull --ff-only` completed before PM-01 edits. PM-01 source review is complete, while runtime acceptance remains pending. Audit the exact scope and obtain the relevant approval before future application edits.

**Requirements:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22

### DEC-DESIGN — Scope, UI and security approval

**status:** partially approved — PM-01 Overview integration only

**owner:** User

**context:** The broad 22-screen concept and high-risk actions remain unapproved. The user supplied a dashboard screenshot and explicitly asked to integrate the current code into that design.

**options:** Approve module by module; confirm fail-closed policy and credential storage.

**resolution:** For PM-01 only, implement the Overview shell and bind visible actions to the existing VPN page/state, existing local VPN/proxy health checks, Chrome Dev launcher, and Settings page. Show proposed modules without current code as disabled and labeled Planned. Keep the native Rust/eframe stack, existing credential/process behavior, and current security limits. Do not invent CPU/RAM/storage/service/work-mode values or claim internal network/proxy end-to-end health. This does not approve PM-02 or any future module.

**gate:** PM-01's bounded Overview scope is approved by the user's direct implementation request on 2026-12-18. All other screens and behaviors remain gated; PM-01 is not DONE until its acceptance evidence is recorded.

**Requirements:** REQ-01, REQ-02, REQ-03, REQ-04, REQ-05, REQ-06, REQ-07, REQ-08, REQ-09, REQ-10, REQ-11, REQ-12, REQ-13, REQ-14, REQ-15, REQ-16, REQ-17, REQ-18, REQ-19, REQ-20, REQ-21, REQ-22


