# Tasks: Edit items in the layer tree

**Input**: [spec.md](spec.md), [plan.md](plan.md), [data-model.md](data-model.md), [contract](contracts/layer-tree.md)

The tasks are sequential if they have no `[P]`. Commit after each step. Then build the application and stop for the user test.

## Step 1: Story 1 - Selection (P1)

- [x] T001 [US1] Replace `selected_layers` and `selected_group` with `selected_nodes` in `crates/ui-egui/src/lib.rs` and `layers.rs`. Keep the two kinds separate (FR-004, FR-005).
- [x] T002 [US1] Add the anchor, the list of visible rows and one function for a plain click, a command click and a Shift-click (FR-001 to FR-003, FR-006).
- [x] T003 [US1] Let the command key add elements on the canvas, and clear the full selection with a click on an empty place (FR-007). Correct the tooltips that name Shift.
- [x] T004 [US1] Test ranges, both kinds, closed parents, shared elements, a missing anchor and Group Layers (FR-008).
- [x] T005 [US1] Do the workspace checks, commit and build. Stop for the user test.

## Step 2: Story 2 - Deletion (P1)

- [x] T006 [US2] Add `Page::without` in `crates/doc/src/delete.rs` with the refusals and their tests (FR-012 to FR-014).
- [x] T007 [US2] Add the random deletion test with a validation and the file text in `crates/io/src/lib.rs` (SC-003).
- [x] T008 [US2] Add the context menu for all items in `layers.rs` with Group Layers and Delete (FR-009 to FR-011).
- [x] T009 [US2] Add the warning window, the Delete key and the canvas menu entry (FR-015 to FR-017).
- [x] T010 [US2] Test the menu, the warning, the keys, the tools and the text fields.
- [x] T011 [US2] Do the workspace checks, commit and build. Stop for the user test.

## Step 3: Story 3 - Names (P1)

- [x] T012 [US3] Add `name_field` in `controls.rs` and `Tab.name_edit` (FR-020, FR-021).
- [x] T013 [US3] Add Rename to the context menu and the text field to the row (FR-018).
- [x] T014 [US3] Add the view of a group or a layer to `properties.rs`. Use `name_field` for all items (FR-019).
- [x] T015 [US3] Test Enter, Esc, an empty name, a lost row, locks and equal text in both places.
- [x] T016 [US3] Do the workspace checks, commit and build. Stop for the user test.

## Step 4: Stories 4 and 5 - Card (P2, P3)

- [ ] T017 [US4] Add the edge handle, the limits and the saved width (FR-022 to FR-024).
- [ ] T018 [US5] Remove the grip mark from the title rows (FR-025).
- [ ] T019 [US4] Test the limits, an invalid saved value, the canvas input and the minimum window size.
- [ ] T020 [US4] Do the workspace checks, commit and build. Stop for the user test.

## Step 5: Completion

- [ ] T021 Get the independent review of the deletion from an Orca worker. Correct the findings.
- [ ] T022 [P] Add the notes to specifications 002, 004, 010, 012, 015 and 020. Update `docs/architecture.md`.
- [ ] T023 Do the quickstart. Record the results and the screenshots in `verification.md`.
- [ ] T024 Set the specification status and ask the user for the merge approval.
