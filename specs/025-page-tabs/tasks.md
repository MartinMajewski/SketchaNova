# Tasks: Page tabs on the layer panel and clear snap icons

**Input**: [spec.md](spec.md), [plan.md](plan.md), [contract](contracts/page-tabs.md)

## Step 1: Story 3 - Snap icons and icon buttons (P1)

- [x] T001 [US3] Draw `snap-grid.svg` and `snap-points.svg`. Remove the two Phosphor magnets (FR-010).
- [x] T002 [US3] Show only icons with tooltips and accessible names in the view bar (FR-011).

## Step 2: Stories 1 and 2 - Page tabs (P1, P2)

- [x] T003 [US1] Draw the tabs and the card in one area in `page_tabs.rs` (FR-001 to FR-005, FR-009).
- [x] T004 [US2] Add the scroll area, the page list and the limit for long names (FR-006 to FR-008).
- [x] T005 Rename the page strip to view bar and add the two terms to the glossary (FR-013).
- [x] T006 Test the tabs, the list, the menu, and the hit areas with 1, 3 and 30 pages (FR-012). Do the workspace checks, commit and build. Stop for the user test.

## Step 3: Completion

- [ ] T007 Get the independent review from an Orca worker. Correct the findings.
- [x] T008 [P] Update `docs/architecture.md`, `docs/defects/page-strip-overlap.md` and the specifications 001, 004 and 017.
- [ ] T009 Do the quickstart. Record the results in `verification.md`.
- [ ] T010 Set the specification status and ask the user for the merge approval.
