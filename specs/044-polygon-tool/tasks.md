# Tasks: Polygon tool and polygon constraint

Paths start at the repository root. The decisions are in [plan.md](plan.md).
Do the tasks in sequence. Each file has one writer at a time.

## Phase 1 — Model (US2, US3, US4, US5)

**Test**: the independent tests of stories 2 to 5 in [spec.md](spec.md) operate through the functions of `crates/sketch` and `crates/doc`.

- [x] T001 [US2] In `crates/sketch`, add the constraint type, its check, its equations and `add_polygon` (decisions 1 to 3 and 12). Test both circles, both turn directions and 3 to 64 sides.
- [x] T002 [US2, US4] Add the value lock and the drags of a corner, the centre and the circumference (decisions 4 and 5). Test them with each other constraint and dimension.
- [x] T003 [US3] Add the changes of Diameter, Circle and Sides (decision 6). Test identities, styles, the profile, removed constraints, a locked diameter and refusals.
- [x] T004 [US5] Add the replacement and its callers (decision 7). Test each number of sides for both circles, and each new constraint for its effect.
- [x] T005 [US5] Add the rules for the full polygon and the text of the refusal by the lock (decisions 8 and 9).
- [x] T006 In `crates/io` and `crates/doc`, add format 7, clipboard 6, the fixture and the checks of files. Test incorrect files and all earlier formats.
- [x] T007 Add the long release tests for SC-002 to SC-005 and SC-008. Record the times.
- [x] T008 Get the independent review of phase 1. Correct the accepted findings.

## Phase 2 — Tool (US1, US6)

**Test**: the independent tests of stories 1 and 6 operate in the app.

- [x] T009 [US1] Make the tool modes general, and add the tool with its two modes, icons and preview (decisions 10 and 12).
- [x] T010 [US1] Add the number of sides with the field, the arrow keys and the preference (decision 11).
- [x] T011 [US6] Test snap, connections, cancellation, Undo, the target rules and the command catalogue.

## Phase 3 — Panel and canvas (US3, US4, US5)

**Test**: the independent tests of stories 3 to 5 operate in the app.

- [x] T012 [US3] Add the group Polygon for the four selections (decision 13).
- [x] T013 [US4] Add the value lock control, the polygon dimension with its key lock, the flash and the tooltip (decisions 14 to 16).
- [x] T014 [US5] Add the symbol and the list row, and the notices for removed and replaced constraints (decision 17).
- [x] T015 Update the glossary, the architecture, `README.md`, `ATTRIBUTION.md` and the references in the earlier specifications.

## Phase 4 — Verification

- [X] T016 Run all checks and take pictures of the app. Write `specs/044-polygon-tool/verification.md`.
- [ ] T017 Get the independent review from a different model family. Correct the accepted findings.
- [x] T018 Correct the findings of the second review, with a regression test for each one.
- [ ] T019 Correct the findings of the third review. Add a regression test for each correction.
