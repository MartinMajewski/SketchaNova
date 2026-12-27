# Tasks: Scroll buttons for the page tabs

**Input**: [spec.md](spec.md), [plan.md](plan.md)

## Step 1: Story 1 - Scroll the page tabs with two buttons (P1)

- [x] T001 [US1] Add the icons `caret-left.svg` and `caret-right.svg`, and change `ATTRIBUTION.md`.
- [x] T002 [US1] Add the two buttons, the space, the steps and the hold in `crates/ui-egui/src/page_tabs.rs` (FR-001 to FR-009).
- [x] T003 [US1] Add the tests from the plan. Correct the tests that use the earlier position of the tabs.
- [x] T004 Add the two terms to the glossary (FR-010). Refer to this specification in specification 025.
- [x] T005 Do the workspace checks, take screenshots, commit and build. Stop for the user test.

## Step 1b: Findings of the user test (P1)

- [x] T007 [US1] Show the page list button and Add page at the right end at all times (FR-011, FR-012).
- [x] T008 Give each menu its space with one shared function, and add the test that measures it (FR-013, FR-014).
- [x] T009 Add the design rule to `AGENTS.md`. Do the workspace checks, take screenshots, commit and build. Stop for the user test.

## Step 1c: Story 2 - Keys for the selected page (P1)

- [x] T010 [US2] Add the selected state of a page, its look and its end (FR-015, FR-016).
- [x] T011 [US2] Add Enter, the second click and the command key with Backspace, with the lock rules (FR-017 to FR-019).
- [x] T012 [US2] Show the keys in the page menu (FR-020). Add the tests.
- [x] T013 Do the workspace checks, take screenshots, commit and build. Stop for the user test.

- [x] T014 [US2] Make the selected look and the tab one shape (FR-015, finding of the user test).
- [x] T015 Put a space between a key symbol and a key name in all shortcut texts (FR-021, request of the user).
- [x] T016 Correct the findings of the independent review, add the tests and write `verification.md`.

## Step 2: Completion

- [x] T006 Set the specification status and ask the user for the merge approval.
