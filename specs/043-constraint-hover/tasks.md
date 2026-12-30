# Tasks: Common highlight of a constraint in the list and on the canvas

Paths start at the repository root. The decisions are in [plan.md](plan.md).
Do the tasks in sequence. Each file has one writer at a time.

## Phase 1 — Highlight (US1, US2, US3)

**Test**: the three independent tests of [spec.md](spec.md) operate.

- [x] T001 [US1] In `crates/ui-egui/src/{lib,constraint_list,properties}.rs`, add the state, and make the row under the pointer glow (decisions 1, 2 and 6). In `canvas.rs` and `constraint_marks.rs`, make the same constraint glow on the canvas (decision 5). Test each part of a row, the equal positions and the visible state glow.
- [x] T002 [US2] In `canvas.rs` and `constraint_marks.rs`, set the state from the pointer on the canvas, with the related elements (decisions 3 and 7). Test symbols, acting and derived dimensions, and each condition without a glow.
- [x] T003 [US2] In `constraint_list.rs`, scroll one time to a hidden row (decision 8). Test a long list in both directions.
- [ ] T004 [US3] Test locked elements, sketches and groups, projected elements, composed profiles, a selected dimension, two selected elements, Undo and the SVG export (decisions 4 and 9).
- [ ] T005 Update `docs/architecture.md` and the references in specifications 036 and 037.

## Phase 2 — Verification

- [ ] T006 Run all checks and take pictures of the app. Write `specs/043-constraint-hover/verification.md`.
- [ ] T007 Get the independent review from a different model family. Correct the accepted findings.
