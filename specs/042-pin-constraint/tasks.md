# Tasks: Pin constraint and derived dimensions

Paths start at the repository root. The decisions are in [plan.md](plan.md).
Do the tasks in sequence. Each file has one writer at a time.

## Phase 1 — Solver, model and file (US1 to US5)

**Test**: `cargo test --workspace` shows the pin, the anchor and the change between acting and derived dimensions without the interface.

- [x] T001 [US1] [US2] In `crates/sketch/src/{constraint,solver,index}.rs`, give `Fixed` on a point its effect (plan decisions 1, 2 and 7). Test each type of point, a drag, a typed value, Join, a chain of coincident points, two pins at different positions and a moved projection source.
- [x] T002 [US1] In `crates/sketch/src/constraint.rs`, add `ConstraintCommand::Pin` for one or more points (decision 3). Test the refusals of FR-008 and a point that only dimensions fix.
- [x] T003 [US3] In `crates/sketch/src/solver.rs`, make the pinned part the anchor (decision 6). Test each combination of pinned ends in both sequences for each dimension type.
- [x] T004 [US4] In `crates/sketch/src/{constraint,dimension,solver,index}.rs`, add `derived`, `is_fixed` and the live value (decisions 2, 4 and 8). Test two pins, angles, the second width of a rectangle, projected parts, locked parts and the counts.
- [x] T005 [US4] [US5] Add `Geometry::sort_dimensions` and `Geometry::fixing` (decisions 5 and 9). Test the sequence with two or more dimensions, a pin after a distance and each type of deletion.
- [x] T006 [US5] In `crates/doc/src/{lib,validate}.rs` and `Tab::record`, call the function for changed sketches (decisions 11 and 12). Test one step, Undo and Redo.
- [x] T007 In `crates/io`, add format 6 and clipboard 5 with a fixture (data-model.md). In `Geometry::insert`, ignore pins (decision 10). Test all earlier versions and a round trip.
- [x] T008 Add the random test of SC-001 and the release time test of SC-008.

## Phase 2 — Pin and derived dimensions in the interface (US1 to US5)

**Test**: checks 1 to 5, 7 to 10 and 13 of [quickstart.md](quickstart.md) operate.

- [x] T009 [US1] Update `docs/glossary.md` and `crates/ui-egui/src/glossary.rs` in the same commit. Then add the Pin tool, its icon and its catalogue entry (decision 13; FR-004 to FR-007, FR-009). Give the placeholder Reference Dimension its new name in the catalogue and in the contract of specification 002.
- [x] T010 [US4] In `dimension_tool.rs` and `draw_tool.rs`, add the preview with parentheses and the click without a field (decision 14).
- [x] T011 [US4] In `dimension_marks.rs`, `constraint_marks.rs` and `constraint_list.rs`, add the parentheses, the tooltip and the disabled field (FR-015, FR-017 and FR-018).
- [x] T012 [US5] Show the notice when a dimension changes its state (FR-013 and FR-021).

## Phase 3 — Selection and information area (US6)

**Test**: checks 6, 11 and 12 of [quickstart.md](quickstart.md) operate.

- [x] T013 [US6] In `crates/ui-egui/src/{lib,canvas}.rs`, add the selected dimension, its look, the context menu and the Delete key (decisions 15 to 17).
- [x] T014 [US6] In `crates/ui-egui/src/properties.rs`, add the information area with the texts of [contracts/properties-panel.md](contracts/properties-panel.md), and move the present texts (decision 19). Add `info.svg` and update `ATTRIBUTION.md`.
- [ ] T015 [US6] Add the properties of a dimension with the parts of `constraint_list.rs` (decision 18).
- [ ] T016 Update `docs/architecture.md`, `README.md` and the references in specifications 002, 033, 037, 039 and 041.

## Phase 4 — Verification

- [ ] T017 Run all checks and the quickstart. Write the results, the screenshots and the limits in `specs/042-pin-constraint/verification.md`.
- [ ] T018 Get the independent review from a different model family. Correct the accepted findings.
