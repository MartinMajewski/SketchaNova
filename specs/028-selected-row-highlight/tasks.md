# Tasks: Highlight the full row of a selection in the layer tree

**Input**: [spec.md](spec.md), [plan.md](plan.md)

## Step 1: Story 1 - See the selection in the closed tree (P1)

- [x] T001 [US1] Add the mark to the group, sketch and profile rows in `crates/ui-egui/src/layers.rs` (FR-001 to FR-005).
- [x] T002 [US1] Add the tests from the plan. Correct the tests that expect the earlier look.
- [x] T003 Refer to this specification in specification 013.
- [x] T004 Do the workspace checks, take a screenshot, commit and build. Stop for the user test.

## Step 1b: Stories 2 to 4 - Change request of the user test (P1)

- [x] T005 [US2] Open the tree to the selected element and scroll to it. Keep the selection when a marked row opens (FR-005, FR-006).
- [x] T006 [US3] Ignore the plain click on an element of an inactive sketch (FR-007).
- [x] T007 [US4] Add the red lock and the flash (FR-008 to FR-011).
- [x] T008 Add the tests. Refer to this specification in specifications 007, 013, 020 and 026.
- [ ] T009 Do the workspace checks, take a screenshot, commit and build. Stop for the user test.

## Step 2: Completion

- [ ] T010 Set the specification status and ask the user for the merge approval.
