# Tasks for specification 032

Use [the specification](spec.md) and [the plan](plan.md).
Complete each phase before the next phase. Test one line first. Then test the other stories.

## Phase 1 — sketch

- [X] T001 [P] [US3] Transfer points, elements and constraints in `crates/sketch/src/transfer.rs`. Test common points and copies.
- [X] T002 [P] [US5] Apply the rule for an open profile in `crates/sketch/src/profile.rs`. Test the last shape and the released rows.
- [X] T003 [US4] Test the drawing order and the holes in `crates/sketch/src/profile.rs`.

## Phase 2 — doc

- [X] T004 [US1] Calculate the move on a copy in `crates/doc/src/move_elements.rs`. Test the target position and locks.
- [X] T005 [US2] Move a selection in sequence in `crates/doc/src/move_elements.rs`. Test shared elements and whole profiles.
- [X] T006 [US3] Update projections in `crates/doc/src/move_elements.rs`. Test points, loops and lost sources.
- [X] T007 [US4] Add elements to a profile in `crates/doc/src/move_elements.rs`. Test both sketches and refusals.
- [X] T008 [US5] Use the same rule for Remove from Profile in `crates/doc/src/lib.rs`. Test the effects for one and two profiles.

## Phase 3 — ui-egui

- [X] T009 [US1] Show the drop position in `crates/ui-egui/src/layers.rs`. Test closed, empty, hidden and locked sketches.
- [X] T010 [US2] Resolve the selection in `crates/ui-egui/src/layers.rs`. Test a drag of a selected and an unselected element.
- [X] T011 [US3] Show both notices in `crates/ui-egui/src/lib.rs`. Test the numbers.
- [X] T012 [US4] Enable the grips in `crates/ui-egui/src/layers.rs`. Test the profile rows and the drop depth.
- [X] T013 [US5] Confirm the move or the command in `crates/ui-egui/src/lib.rs`. Test Cancel, Escape, changes and Undo.

## Phase 4 — documents and checks

- [X] T014 [P] Update `docs/architecture.md` and the references in `specs/{011-reorder-layer-tree,019-sketch-profiles,022-undo-redo}/spec.md`.
- [X] T015 [P] Test random pages and Undo. Record the results in `specs/032-move-between-sketches/verification.md`.
- [X] T016 Run the workspace checks and the release build. Record the results and limits in `specs/032-move-between-sketches/verification.md`.

## Correction after review

- [X] T017 [US2] Test and correct drops of composed profiles in `crates/ui-egui/src/layers.rs`.
- [X] T018 [US1] Use the same validation notice for moves and other changes in `crates/ui-egui/src/lib.rs`.
- [X] T019 Repeat the workspace checks and release build. Update `specs/032-move-between-sketches/verification.md`.

## Independent review

- [X] T020 [US5] Keep all released rows at the position of the profile in `crates/sketch/src/profile.rs`.
- [X] T021 [US3] Exclude joined points from the constraint count in `crates/doc/src/move_elements.rs`.
- [X] T022 [US4] Test and correct the open profile target, row gaps and scroll limits in `crates/ui-egui/src/layers.rs`.
- [X] T023 Repeat the random test with a check of the row sequence. Record all results in `specs/032-move-between-sketches/verification.md`.
