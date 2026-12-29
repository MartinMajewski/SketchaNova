# Tasks: Arc tool and tool modes

**Input**: [spec.md](spec.md), [plan.md](plan.md), [quickstart.md](quickstart.md)

The tests of a task are in the same commit as its code. Run the checks of `AGENTS.md` before each commit.

## Phase 1 — Arc tool (stories 1, 2, 4 and 5)

- [x] T001 Add `arc_through` and `Geometry::add_arc` in `crates/sketch/src/model.rs`, with the random test of SC-002 (plan decisions 1 to 3).
- [x] T002 Add `DrawKind::Arc(ArcMode)`, the third click, the direction and the prompts in `crates/ui-egui/src/draw_tool.rs` (decisions 4 to 8).
- [x] T003 Connect the tool in `crates/ui-egui/src/lib.rs`: placement, connections, one step, automatic profiles and the question for an open profile (decision 10). Change the placeholder tests from Arc to Polygon. Set the status in `catalogue.rs` and in the command catalogue of specification 002 in the same commit.
- [x] T004 Add the snap to centres, the connection mark and the preview with radius and angle in `crates/ui-egui/src/canvas.rs` (decisions 8, 9 and 11).
- [x] T005 Add `crates/ui-egui/src/tests/arc.rs` with the tests of FR-001 to FR-015. Record the results of phase 1 in `verification.md`.

## Phase 2 — Tool modes in the ribbon (story 3)

- [x] T006 Add the terms Tool mode and Mode menu to `docs/glossary.md` and to the glossary window.
- [x] T007 Move the two icons to `assets/icons/commands/`. Update `ATTRIBUTION.md` and the icon tests.
- [ ] T008 Add `modes` to the catalogue and the current mode to `RibbonPrefs` (decision 12). Update the command catalogue of specification 002 in the same commit.
- [ ] T009 Add the chevron, the long click, the mode menu and the ribbon width in `crates/ui-egui/src/ribbon.rs` (decisions 13 to 15).
- [ ] T010 Add the modes to the row in the category menu, and use the mode icon and the class colours at all locations of decision 17 (decisions 16 and 17).
- [ ] T011 Show the mode in the properties panel (decision 18).
- [ ] T012 Update `docs/architecture.md`, `README.md` and the references in specifications 002 and 030.
- [ ] T013 Record the results of phase 2 and the pictures in `verification.md`.

## Phase 3 — Review and delivery

- [ ] T014 Correct the accepted findings of the independent review.
- [ ] T015 Run all checks and [quickstart.md](quickstart.md). Record the build number, the results, the screenshots and the limits in `verification.md`.

## Sequence

T001 → T002 → T003 → T004 → T005, then T006 to T013 in sequence. Both phases change `lib.rs` and `canvas.rs`, thus one worker does them one after the other.
