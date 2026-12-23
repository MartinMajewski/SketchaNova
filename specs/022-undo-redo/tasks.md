# Tasks: Undo and redo

**Input**: [spec.md](spec.md), [plan.md](plan.md), [data-model.md](data-model.md), [contract](contracts/edit-menu.md)

The tasks are sequential if they have no `[P]`. Commit after each step. Then build the application and stop for the user test.

## Step 1: Story 1 - Undo and redo a change (P1)

- [x] T001 [US1] Add `crates/engine` with `History` and its tests (FR-002, FR-004, FR-005). Add the random test (SC-001). Update the licence list if necessary.
- [x] T002 [US1] Add the history to `Tab`, and record a completed change at the end of the frame (FR-001, FR-003, FR-007, FR-018).
- [x] T003 [US1] Add the Edit menu and the shortcuts to `menu_bar.rs` and to the contract of specification 003 (FR-011 to FR-013).
- [x] T004 [US1] Obey text fields, drags, windows and active tools (FR-014, FR-015). Let Undo remove the first point of the Line tool.
- [x] T005 [US1] Test the scenarios and the edge cases of Story 1. Do the workspace checks, commit and build. Stop for the user test.

## Step 2: Story 2 - One action is one step (P1)

- [x] T006 [US2] Record a text edit before the command of the same click (FR-008).
- [x] T007 [US2] Add the names from the difference in `crates/engine`, and the names of the commands in `ui-egui` (FR-011a).
- [x] T008 [US2] Test one step for each action of FR-001, cancelled actions and automatic profiles (FR-009, FR-010, SC-002).
- [x] T009 [US2] Do the workspace checks, commit and build. Stop for the user test.

## Step 3: Story 3 - See the place of the change (P2)

- [x] T010 [US3] Keep the page and the selection of each step, and restore them (FR-016, FR-017).
- [x] T011 [US3] Test a change on a different page, a deleted page, the selection and the view. Do the workspace checks, commit and build. Stop for the user test.

## Step 4: Story 4 - Delete without a question (P2)

- [x] T012 [US4] Remove the three question windows for deletions. Add the notice for lost projections (FR-019, FR-020).
- [x] T013 [US4] Test each deletion and its Undo, also with lost projections (FR-009). Do the workspace checks, commit and build. Stop for the user test.

## Step 5: Completion

- [ ] T014 Get the independent review from an Orca worker. Correct the findings.
- [x] T015 [P] Add the notes to specifications 003, 004, 012, 019 and 021. Update `docs/architecture.md`.
- [x] T016 Measure SC-003 and SC-004. Do the quickstart. Record the results and the screenshots in `verification.md`.
- [ ] T017 Set the specification status and ask the user for the merge approval.
