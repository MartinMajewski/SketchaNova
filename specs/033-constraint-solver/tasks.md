# Tasks for specification 033

Use [the specification](spec.md), [the plan](plan.md) and [the research](research.md).
Complete each phase before the next phase. Each phase ends with its tests and a commit.

## Phase 1 - solver

- [x] T001 [US1] Take `Mat`, `solve` and the rank functions of SolidCraft into `crates/sketch/src/linalg.rs`, with their tests. Remove the counters. Add the rows to `ATTRIBUTION.md`.
- [x] T002 [US1] Make the coordinate classes, the constants, the connected part and the active constraints in `crates/sketch/src/solver.rs`. Test common points, chains and two different constants.
- [x] T003 [US1] Add the error values, the arc rules, the iteration and `settle` with its steps. Test each constraint, the exact old values and the checks after a solution.
- [x] T004 [US1] Add `drag` with the method of `cursor.rs`. Test a rectangle, a point on each curve and a target that is not possible.
- [x] T005 [US3] Add the degrees of freedom and the names of the conflict.
- [x] T006 Measure one drag picture with 100 lines and 100 Perpendicular constraints in a release build. If it needs more than 8 ms, take `sparse.rs` too. Record the result in `verification.md`.

## Phase 2 - model and pages

- [x] T007 [US1] Call `settle` in `move_in` and `set_shape`. Test typed values, Join and equal results without constraints.
- [x] T008 [US1] Call `drag` in `drag_control`. Change `can_drag` and `Index`. Test locks, projections and the free end of an arc.
- [x] T009 [US1] Change `follow_projected`. Test a source that moves away and back.
- [x] T010 [US2] [US3] Add `Geometry::constrain` and the state of a constraint. Test the held geometry, each refusal and the selection of more than one line.
- [x] T011 [US2] [US4] Add the page functions for a new and a deleted constraint in `crates/doc/src/lib.rs`. Test locked sketches and groups.
- [x] T012 [US1] Test 10,000 random drags and 10,000 random sketches with new constraints. Compare random moves without constraints with the old code.

## Phase 3 - interface

- [x] T013 [US2] Add `crates/ui-egui/src/constrain_tool.rs` and its routing. Test picks, prompts, Escape, right-click, Undo, and hidden and locked sketches.
- [x] T014 [US2] Run the commands on a selection. Make the three commands available in `catalogue.rs` and in the command catalogue of specification 002, in the same commit.
- [x] T015 [US4] Add `crates/ui-egui/src/constraint_marks.rs`. Test the positions, the size at each zoom, the tooltip and the SVG export.
- [x] T016 [US4] Add the state, the delete button and the highlight in `properties.rs`. Remove the mock text.

## Phase 4 - documents and checks

- [x] T017 [P] Update the glossary (two files), `docs/architecture.md`, `README.md` and the references in specifications 004, 012, 019 and 030.
- [x] T018 Run the workspace checks and the release build. Take screenshots of a rectangle with its symbols and of a refusal. Record the results and limits in `verification.md`.
- [x] T019 Independent review by a model of a different provider. Correct the accepted findings.

## Correction after review

- [x] H1 Refuse a collapsed circle or arc. Exclude a Coincident constraint with a curve's own point.
- [x] H2 Keep a coordinate conflict in its connected part. Check both extremes of the fixed values.
- [x] H3 Check each step of an arc turn. Release a hold that prevents movement.
- [x] H4 Limit the time for a refusal. Give only the necessary names. Give the size limit without names.
- [x] H5 Keep the centre for a typed radius if possible. Show the reason for a refusal.
- [x] M1 Exclude the first choice before the search for the next part.
- [x] M2 Test the remaining freedoms before the refusal of a rule at a tangent.
- [x] M3 Permit the rank check after a solution with fixed radii.
- [x] M5 Release both curves if the point cannot move with the holds.
- [x] L1 Hide the symbols of hidden elements.
- [x] L2 Stop the tool if the first choice disappears. Give the correct notice and Undo name.
- [x] Show the first choice in the selection colour. Replace the Perpendicular picture.
- [x] Repeat the release measurements and random tests. Compare 10,000 reachable arc targets.

## Correction after the second examination

- [x] Replace the solver clocks with a deterministic work limit. Check directions before the numerical attempts.
- [x] Compare the results, names and geometry of two identical commands on a chain with 400 coordinates.
- [x] Use the size of the connected part for the tangent test. Check four radii at two positions and the fourth right angle.
- [x] Check the core crates for clocks. Repeat the workspace checks and the release build.
- [x] Run the release measurements and the three random tests in sequence after compilation.

## Correction after the user test

- [x] T020 [US2] Keep the length of the second line of Perpendicular and turn it around the correct point.
- [x] T021 [US3] Return the ids of the constraints and of the locked elements that prevent a new constraint. Separate the texts.
- [x] T022 [US3] Show the warning on the canvas and let the symbols or the lock blink (FR-025).
- [x] T023 [US2] Select the elements after the tool adds a constraint. Keep the symbols visible.
- [x] T024 [US3] Explain why a constraint cannot move projected geometry.
