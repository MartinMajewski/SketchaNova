# Tasks: Dimension constraints

Paths start at the repository root. The decisions are in [plan.md](plan.md), the stored data in [data-model.md](data-model.md).
Do the tasks in sequence. Only the tasks with `[P]` can run in parallel. Each file has one writer at a time.

## Phase 1 — Solver and model (US1, US2, US5)

**Test**: all rows of FR-004 work through the `Geometry` functions, without the interface.

- [x] T001 [US1] In `crates/sketch/src/{constraint,index,solver}.rs`, replace the three equal lists of solved types with `ConstraintKind::has_effect`. Dimensions stay without an effect in this commit. All present tests pass without a change.
- [x] T002 [US1] In `crates/sketch/src/constraint.rs`, move the part of `constrain` that solves, finds the conflict and checks for a new rule into one private function. No behaviour changes.
- [x] T003 [US1] In `crates/sketch/src/solver.rs`, add the error values for Distance, Radius and Angle with the side of plan decision 2, and the free radius of decision 3. Accept a line before a point for Distance in `check_refs`. Let `has_effect` accept valid dimensions. Test each type, both sides, arcs, full arcs, locks and projections.
- [ ] T004 [US1] [US2] In `crates/sketch/src/solver.rs`, add the preferred movements (decision 4) and the 8 steps for a large change (decision 5). Test FR-003, a rectangle side, two parallel lines and the change from 5 to 175 degrees.
- [ ] T005 [US1] Add `crates/sketch/src/dimension.rs` with `dimension_of`, add, change, move and `dimension_layout` (decisions 8 to 12). Add `Constraint::place`. Test the table, the layout, the supplement and a dimension without a position.
- [ ] T006 [US5] In `crates/sketch/src/model.rs`, refuse a typed radius that a dimension controls, with its name. Test contradictions, no new rule and unchanged geometry after a refusal, for new and changed values.
- [ ] T007 Add the random test for SC-001 and the release time test for SC-002. Write the results in `specs/039-dimension-constraints/verification.md`. List each present test that failed because a stored dimension now has an effect.

## Phase 2 — File format and page commands (US4)

**Test**: a project with positions is equal after save and open. All earlier fixtures open.

- [ ] T008 [US4] In `crates/doc/src/lib.rs`, add the page commands to add, change and move a dimension, with the rules for locked and hidden sketches and the update of projections. In `validate.rs`, check `place`.
- [ ] T009 [US4] In `crates/io`, add format 5 and clipboard 4 without a conversion of data. Add `format-5-sample.json`. Test formats 1 to 4, clipboard 1 to 3, the round trip, paste and the move to a different sketch.

## Phase 3 — Interface

- [ ] T010 [US1] Add `crates/ui-egui/src/dimension_marks.rs`: drawing, hit rectangle, colours, blinking and tooltip (FR-013 to FR-017). Remove the symbols of dimensions from `constraint_marks.rs`.
- [ ] T011 [US1] Add `crates/ui-egui/src/dimension_tool.rs` with the tool and the field, for Distance and Radius / Diameter (FR-004 to FR-012). Connect `draw_tool.rs`, `canvas.rs` and `lib.rs`.
- [ ] T012 [US2] Add Angle to the tool, with the preview of the angle and its supplement.
- [ ] T013 [US3] Add the command Dimension to the tool.
- [ ] T014 [US4] Add the double-click, the drag of the text with its lock reaction, and the number field in `constraint_list.rs` (FR-018, FR-019).
- [ ] T015 [P] Update `catalogue.rs` and the command catalogue of specification 002 (FR-022), `glossary.rs` and `docs/glossary.md`, `docs/architecture.md`, `README.md`, and the references in specifications 004, 033, 036 and 037.
- [ ] T016 Test the interface items of the plan, and that the SVG export contains no dimensions (FR-020).

## Phase 4 — Verification

- [ ] T017 Run all checks and [quickstart.md](quickstart.md) with temporary copies. Save the screenshots, the build number, the results and the limits in `verification.md`.
- [ ] T018 Correct the accepted findings of the independent review.
