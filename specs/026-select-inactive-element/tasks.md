# Tasks: Select an element of an inactive sketch

**Input**: [spec.md](spec.md), [plan.md](plan.md)

## Step 1: Stories 1 and 2 - Click and tooltip (P1)

- [x] T001 [US1] Add `Page::pick_inactive` with a test in `crates/doc` (FR-001, FR-004).
- [x] T002 [US1] Use the element for the highlight and the click in `crates/ui-egui/src/canvas.rs` (FR-001 to FR-005, FR-008).
- [x] T003 [US2] Add the second line of the tooltip (FR-006, FR-007).
- [x] T004 Add the canvas tests from the plan. Refer to this specification in specification 004.

## Step 2: Completion

- [ ] T005 Merge the new state of `025-page-tabs`. Do the workspace checks and take a screenshot with Flange 01.
- [ ] T006 Make a local build. Stop for the user test.
- [ ] T007 Set the specification status and ask the user for the merge approval. Merge 025 first.
