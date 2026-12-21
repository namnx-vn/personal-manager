# Validation

## Verdict

Structure: PASS · Content lint: PASS (0 error(s), 32 warning(s)) · Application behaviour: NOT VERIFIED

## Current PM-00 reconciliation note — 2026-12-18

The generated verdict and warning inventory above predate the repository-source reconciliation and are retained as historical output; they do not validate the current plan documents. No plan-generation/validation script is present in this checkout. PM-00 was checked with static JSON parsing and source-anchor/path cross-reference checks only. No Cargo, application, browser, WSL or VPN runtime checks were run; application behavior remains NOT_VERIFIED.

## Structural validation

PASS — schema, unique IDs, cross-references, requirement/task/test coverage, acyclic dependency graph, root discovery and terminal integration, exact generated document content, attachment inventory and progress checkpoint set.

## Content lint

PASS — 0 error(s), 32 warning(s).

| Severity | Code | Where | Message |
| --- | --- | --- | --- |
| WARN | L006 | tasks/PM-01.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-02.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-03.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-04.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-05.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-06.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-07.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-08.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-09.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-10.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-11.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-12.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-13.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-14.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-15.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-16.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-17.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-18.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-19.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-20.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-21.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | L006 | tasks/PM-22.anchor_ids | no source anchor: graph link will be NOT_VERIFIED; P0 must confirm real files |
| WARN | Q002 | PM-00/PM-13.audit | Near-duplicate task content |
| WARN | Q002 | PM-03/PM-15.audit | Near-duplicate task content |
| WARN | Q002 | PM-08/PM-06.audit | Near-duplicate task content |
| WARN | Q002 | PM-09/PM-17.audit | Near-duplicate task content |
| WARN | Q002 | PM-12/PM-05.audit | Near-duplicate task content |
| WARN | Q002 | PM-15/PM-14.audit | Near-duplicate task content |
| WARN | Q002 | PM-17/PM-16.audit | Near-duplicate task content |
| WARN | Q002 | PM-19/PM-20.audit | Near-duplicate task content |
| WARN | Q002 | PM-20/PM-09.audit | Near-duplicate task content |
| WARN | Q002 | PM-21/PM-03.audit | Near-duplicate task content |

Content lint is heuristic: it flags placeholder text, copy-pasted boilerplate and under-specified items. A clean result does not mean the plan is correct or complete.

## Counts

282 files · 22 requirements · 23 tasks · 69 checkpoints · 44 planned tests · profile full.

## Limits

Not checked: actual application behavior, source truth, external contracts, design fidelity, privacy review, or test execution. Human/agent review of semantics and evidence still required.

## Design validation

PASS — asset SHA-256/size, static observation freshness, observed-token traceability, screen mapping, state coverage records, linked visual tests and open decision gates. Semantic fidelity, actual HTML runtime and visual tests are not verified.

## Execution gates

Semantic review (declared): NOT_VERIFIED.

Not READY: PM-00, PM-01, PM-02, PM-03, PM-04, PM-05, PM-06, PM-07, PM-08, PM-09, PM-10, PM-11, PM-12, PM-13, PM-14, PM-15, PM-16, PM-17, PM-18, PM-19, PM-20, PM-21, PM-22. Live evidence recheck required.
