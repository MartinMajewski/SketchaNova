# Tasks for specification 036

## Phase 1 · Setup

- [x] T001 Check the approved [specification](spec.md), [plan](plan.md) and [contract](contracts/interface.md).

## Phase 2 · Shared query

- [x] T002 Add indexed state checks in crates/sketch/src/solver.rs and index.rs. Test parity with Geometry.

## Phase 3 · US1 · Read the tree (P1)

Check all four combinations in Flange 01 and a temporary sketch.

- [x] T003 [P] [US1] Build and test per-element counts in crates/sketch/src/index.rs per [Attachment](data-model.md#attachment).
- [ ] T004 [P] [US1] Add and test the dashed texture variant in crates/ui-egui/src/scene_tree_icons.rs for Element.style.construction.
- [ ] T005 [US1] Integrate the bar, icon, Rename and tooltips in crates/ui-egui/src/layers.rs. Test the row layout and tints.

## Phase 4 · US2 · Inspect the canvas (P1)

Verify the rectangle sequence of 4, 8, 4, 1 and 0 symbols.

- [ ] T006 [P] [US2] Resolve Tab.selected_nodes and Tab.selection in crates/ui-egui/src/canvas.rs and lib.rs per [Transitions](data-model.md#transitions).
- [ ] T007 [P] [US2] Update scoped warnings, anchor collection, placement and tooltips in crates/ui-egui/src/constraint_marks.rs.
- [ ] T008 [US2] Test selection, shared constraints, hover, visibility, placement and warnings in crates/ui-egui/src.

## Phase 5 · Verification

- [ ] T009 Update docs/architecture.md and specs/033-constraint-solver/spec.md.
- [ ] T010 Run [validation](quickstart.md). Record the results and screenshots in verification.md.

## Dependencies and implementation strategy

Complete setup and the query first. Deliver US1 before US2. Check both stories together at the end.
T003 and T004 can run in parallel. T006 and T007 can run in parallel with a common interface.
