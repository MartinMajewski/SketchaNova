# Tasks: One name for a sketch, and a glossary in the Help menu

**Input**: [spec.md](spec.md), [plan.md](plan.md), [data-model.md](data-model.md), [project file](contracts/project-file.md), [glossary](contracts/glossary.md)

The tasks are sequential if they have no `[P]`. Commit after each step. Then build the application and stop for the user test.

## Step 1: Story 2 - Code and project file (P1)

- [x] T001 [US2] Keep the SVG output and the file contents of the present version outside the repository for the comparison.
- [x] T002 [US2] Change the names in `crates/sketch`, `doc`, `engine`, `io` and `ui-egui` (data-model.md).
- [x] T003 [US2] Add the migration step 2 → 3 in `crates/io/src/migrate/sketches.rs` (FR-005 to FR-007). Add a format 3 fixture.
- [x] T004 [US2] Test each old fixture: open it, change the names back, and compare all values (SC-002).
- [x] T005 [US2] Save the two samples of the application in format 3 (FR-008). Compare the SVG output with T001.
- [x] T006 [US2] Do the workspace checks, commit and build. Stop for the user test.

## Step 2: Story 1 - Texts (P1)

- [x] T007 [US1] Change the texts in all crates (contracts/glossary.md, FR-001, FR-002).
- [x] T008 [US1] Add the test that refuses "layer" in other texts (SC-001).
- [x] T009 [US1] Do the workspace checks, look at the screens of all tools, commit and build. Stop for the user test.

## Step 3: Story 3 - Glossary (P2)

- [ ] T010 [US3] Put the 12 terms into `docs/glossary.md`, and add `crates/ui-egui/src/glossary.rs` with the window (FR-011 to FR-014).
- [ ] T011 [US3] Add the Help entry and change the contract of specification 003 (FR-010). Add the test that compares the file and the window.
- [ ] T012 [US3] Do the workspace checks, commit and build. Stop for the user test.

## Step 4: Completion

- [ ] T013 Get the independent review of the migration from an Orca worker. Correct the findings.
- [ ] T014 [P] Update `docs/architecture.md`, `README.md`, the sample description and the notes in earlier specifications.
- [ ] T015 Do the quickstart. Record the results and the screenshots in `verification.md`.
- [ ] T016 Set the specification status and ask the user for the merge approval.
