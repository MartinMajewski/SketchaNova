# Tasks: Layer tree guide lines and row actions

**Input**: [spec.md](spec.md), [plan.md](plan.md), [contract](contracts/layers-panel.md)

All code tasks are sequential, because they change `crates/ui-egui/src/layers.rs`. Commit after each story. Then build the application and stop for the user test.

## Phase 1: Story 2 - Open and close a parent with its row (P1)

- [x] T001 [US2] Add the click rule of FR-013 and use it for groups, layers and profiles. Remove the double-click branches (FR-013 to FR-016).
- [x] T002 [US2] Apply the rules for active tools (FR-017).
- [x] T003 [US2] Replace the count button with plain text in the row body. Remove `disclosure_pill` and `PILL_HEIGHT` (FR-011, FR-012).
- [x] T004 [US2] Add the tooltips and the open state for screen readers (FR-018).
- [x] T005 [US2] Test the four cases for each parent type, the modifiers, the tools, the keyboard and the unsaved mark. Change the tests that use the count button or the double-click.
- [x] T006 [US2] Do the workspace checks, commit and build. Stop for the user test.

## Phase 2: Story 3 - Grip and eye (P2)

- [x] T007 [US3] Put the grip first and the eye last in each row (FR-007 to FR-009).
- [x] T008 [US3] Keep the start depth in `LayerDrag`. Calculate the drop depth from the horizontal movement (FR-010).
- [x] T009 [US3] Test the sequence, the eye column, a narrow panel and the drop depth. Change the drag tests for the new grip position.
- [x] T010 [US3] Do the workspace checks, commit and build. Stop for the user test.

## Phase 3: Story 1 - Guide lines (P1)

- [x] T011 [US1] Divide `DEPTH_STEP` into the root inset and the level step of 12 points (FR-005).
- [x] T012 [US1] Add the vertical glow to `crates/ui-egui/src/theme.rs` and paint one line for each open parent (FR-001 to FR-004, FR-006).
- [x] T013 [US1] Test the number, position, colour and contrast of the lines for four levels.
- [x] T014 [US1] Do the workspace checks, commit and build. Stop for the user test.

## Phase 4: Completion

- [ ] T015 [P] Add the notes to specifications 007, 011, 015, 017 and 019. Update `docs/architecture.md`.
- [ ] T016 Do the quickstart. Record the results and the screenshots in `verification.md`.
- [ ] T017 Set the specification status and ask the user for the merge approval.
