# Tasks: Constraints Equal and Tangent

Paths start at the repository root. The decisions are in [plan.md](plan.md).
Do the tasks in sequence. Each file has one writer at a time.

## Phase 1 — Solver and commands in the model (US1, US2, US3, US4)

**Test**: the independent tests of stories 1 to 4 in [spec.md](spec.md) operate through `Geometry::constrain` and the drag functions.

- [X] T001 [US1] In `crates/sketch/src/{constraint,solver}.rs`, add the equations and the command for Equal (decisions 1, 2, 8 and 9). Test each pair of elements in both sequences, a drag of each part, equal circles with each type of radius change, and more than two elements.
- [X] T002 [US2, US3] In `crates/sketch/src/{constraint,solver}.rs`, add the equations and the command for Tangent without a common end (decisions 3, 4, 7, 8 and 9). Test each pair, the side of the line, the contact from outside and from inside, and the edge cases.
- [X] T003 [US2, US3] In `crates/sketch/src/{solver,index}.rs`, add Tangent at a common end (decisions 5 and 6). Test one common point, Coincident, a chain of Coincident, Join and Separate.
- [X] T004 [US4] Test refusals with causes, rules without an effect, locked and projected elements, and derived dimensions (decision 10).
- [X] T005 Test that all samples and all earlier file formats open with equal geometry (decision 14).
- [X] T006 Add the long release tests for SC-001 to SC-004. Record the times.

- [X] T012 Correct the contact for equal radii. Test mixed commands and drags in 10,000 sketches. Check that free drags move geometry.

### SC-004 release measurements

Each run used 101 pictures after one initial picture. The drag target was 1 mm to the right and 0.5 mm up.

| Other tests | Corner median (ms) | Corner maximum (ms) | Centre median (ms) | Centre maximum (ms) |
|---|---:|---:|---:|---:|
| None | 8.107 | 9.193 | 12.367 | 13.482 |
| Parallel run 1 | 9.403 | 10.657 | 14.138 | 16.041 |
| Parallel run 2 | 9.483 | 17.680 | 18.015 | 47.178 |

The separate run met the limit of 16 ms for each picture. Both parallel runs exceeded the limit. The solver method stays the same.

## Phase 2 — Interface and documents (US1 to US4)

**Test**: the independent tests of [spec.md](spec.md) operate in the app.

- [X] T007 In `crates/ui-egui/src/{constrain_tool,draw_tool,lib}.rs`, add both tools (decision 11). Test prompts, matching elements, selection first, Escape and search.
- [X] T008 In `crates/ui-egui/src/{constraint_marks,catalogue}.rs` and the contract of specification 002, add the reasons, the status and the context menu (decisions 12 and 13).
- [X] T009 Update `docs/glossary.md` with `crates/ui-egui/src/glossary.rs`, `docs/architecture.md`, `README.md` and the reference in specification 033.

## Phase 3 — Verification

- [X] T010 Run all checks and take pictures of the app. Write `specs/045-equal-tangent/verification.md`.
- [X] T011 Get the independent review from a different model family. Correct the accepted findings.
- [X] T013 Correct the findings of the first independent review, with a regression test for each one.
- [X] T014 Correct the four findings of the second review and test mixed groups.
- [X] T015 Reduce the time for a drag of a large connected part.
