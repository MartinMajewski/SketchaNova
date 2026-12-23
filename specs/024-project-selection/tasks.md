# Tasks: Select geometry for a projection in the layer tree

**Input**: [spec.md](spec.md), [plan.md](plan.md), [data-model.md](data-model.md), [contract](contracts/project-tool.md)

The tasks are sequential if they have no `[P]`. Commit after each step. Then build the application and stop for the user test.

## Step 1: Stories 1 and 2 - The choice in the tree and on the canvas (P1)

- [x] T001 [US1] Replace the source and the picked list in `project_tool.rs` with the choice of many sources. Add the click rules and the projection as one change (FR-002, FR-003, FR-005 to FR-009).
- [x] T002 [US1] Give the clicks of the tree to the tool while it is active (FR-001, FR-010, FR-011). Use the range rule of `layers.rs` again.
- [x] T003 [US2] Show and select the candidates of all sources on the canvas (FR-012 to FR-014).
- [x] T004 [US1] Remove Choose Sketch and Select All from the panel. Show the choice in the rows (FR-015).
- [x] T005 [US1] Test the click rules, the canvas, the full sequence with Undo, and that the normal selection stays. Do the workspace checks, commit and build. Stop for the user test.

## Step 2: Story 3 - Display (P2)

- [x] T006 [US3] Show the state of parent rows, dim the refused rows and give the reasons (FR-016, FR-018).
- [x] T007 [US3] Show the target and the number of parts for each source in the panel (FR-017).
- [x] T008 [US3] Test the states and the texts. Measure SC-005. Do the workspace checks, commit and build. Stop for the user test.

## Step 2b: Findings of the user test (P1)

- [x] T013 [US1] Remove the candidates of a row with a click on its check mark (FR-019).
- [x] T014 [US2] Highlight the candidate under the pointer on the canvas and open the tree to it (FR-020, FR-021).
- [x] T015 [US1] Highlight the candidates of the row under the pointer on the canvas, also hidden ones (FR-022).
- [x] T016 Test the three functions. Do the workspace checks, commit and build. Stop for the user test.

## Step 3: Completion

- [x] T009 Get the independent review from an Orca worker. Correct the findings.
- [x] T010 [P] Update `docs/architecture.md`, `docs/glossary.md`, and specification 004 with its contract.
- [x] T011 Do the quickstart. Record the results and the screenshots in `verification.md`.
- [ ] T012 Set the specification status and ask the user for the merge approval.
