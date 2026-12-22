# Tasks: SVG export

**Input**: [plan.md](plan.md), [spec.md](spec.md), [data-model.md](data-model.md), [contracts](contracts/)

`[P]` = the task can run in parallel. Commit each phase separately.

## Phase 1: Base

- [x] T001 [P] `Sketch::point` uses a binary search with a linear fallback, with a test, in `crates/sketch/src/model.rs` (R5)
- [x] T002 [P] `Entity::bounds` gives the exact bounds of an arc, with a test, in `crates/sketch/src/entity.rs` (R4)

## Phase 2: Story 1, export the current page (P1)

- [x] T003 Move the atomic write of `save` into a shared function in `crates/io/src/lib.rs`
- [x] T004 Write `crates/io/src/svg.rs` with `SvgOptions`, `has_geometry`, `to_svg` and `export_svg` (contracts/svg-file.md)
- [x] T005 Test the file content with `usvg` in `crates/io/src/svg.rs`: size, bounds, arcs, names, options, failed export
- [x] T006 Write `crates/ui-egui/src/export.rs`: the export state, the worker thread, the panel with Export and Cancel
- [x] T007 Connect the panel, the save window, the job and the error window in `crates/ui-egui/src/lib.rs` and `properties.rs`
- [x] T008 Change the SVG command to Tool and Implemented in `crates/ui-egui/src/catalogue.rs` and in the catalogue contract of spec 002; set the canvas hint in `canvas.rs`
- [x] T009 Test the panel: open, `Esc`, Cancel, workspace change, unchanged project, file names

## Phase 3: Story 4, icons (P2)

- [x] T010 [P] Add `export.svg` and `file-svg.svg` to `assets/icons/phosphor/` and update `ATTRIBUTION.md`
- [x] T011 Add the two roles in `scene_tree_icons.rs` and paint the workspace icon in `ribbon.rs`, with tests

## Phase 4: Story 2, options (P2)

- [x] T012 Add the seven options with the tooltip texts of the specification to `export.rs`
- [x] T013 Disable Export with the reason if there is no geometry; keep the margin at 0 or more; test both

## Phase 5: Story 3, progress (P3)

- [x] T014 Show the progress bar after 0.5 seconds in `export.rs`, with a test

## Phase 6: Verification

- [x] T015 Update `docs/architecture.md`
- [x] T016 Run the workspace checks and the licence check
- [ ] T017 Do the manual checks of [quickstart.md](quickstart.md), measure the speed and record the results in `verification.md`
