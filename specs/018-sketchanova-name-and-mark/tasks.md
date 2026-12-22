# Tasks: SketchaNova name and mark

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts](contracts/)

Each phase is one work package and one commit. The phases run one after the other. All workspace checks pass at the end of each phase.

## Phase 1: Name and compatibility (package A, Stories 1 and 2, P1)

- [x] T001 [US2] Move `apps/sketchcraft/` to `apps/sketchanova/`. Replace the two spellings of the name in all tracked text files that contain code or build data, with the exceptions of R1. Do not change the documents of package B.
- [x] T002 [US2] Update `Cargo.lock` offline. Prove that only the names of the six own packages change.
- [x] T003 [US1] Move `assets/samples/Flange 01.sketchcraft` to `crates/io/tests/fixtures/Flange 01.sketchcraft` with no change of its content. Make `assets/samples/Flange 01.sketchanova` with only the new `app` value. Update the two tests that read the file.
- [x] T004 [US1] Accept the two application names in `crates/io/src/lib.rs`, write the new one, rename the error to `NotSketchaNova` (FR-006, FR-007)
- [x] T005 [US1] Test in `crates/io/src/lib.rs`: old and new header with old and new extension, a different application, no header, the unchanged format 1 fixture, no upgrade state, new header after Save, old Flange 01 equal to new Flange 01, identical SVG export
- [x] T006 [US1] Accept the two keys in the two places of `crates/io/src/clipboard.rs`, write the new key (FR-011)
- [x] T007 [US1] Test in `crates/io/src/clipboard.rs`: old key, new key, the two keys together, incorrect versions for each key, output with only the new key
- [x] T008 [US1] Make `apps/sketchanova/src/preferences.rs` and call it before `eframe::run_native`, with the failure rule of R3 (FR-010)
- [x] T009 [US1] Test in `apps/sketchanova/src/preferences.rs`: copy, new file exists, the two files exist, no old file, failed copy with a later successful start, no partial file, damaged content, unchanged old file
- [x] T010 [US1] Move the loop of `ask_path` in `crates/ui-egui/src/export.rs` to a common function. Use it for Save As in `crates/ui-egui/src/lib.rs` (FR-009, R8).
- [x] T011 [US1] Set the file filter, the proposed name and the extension rule in `crates/ui-egui/src/lib.rs` (FR-008, FR-009)
- [x] T012 [US1] Test in `crates/ui-egui/src/lib.rs`: each row of the two tables "File names" in data-model.md, capital letters, an existing file after an added extension, Save of an old file to the same path
- [x] T013 [US2] Change the visible texts in `apps/sketchanova/src/main.rs`, `menu_bar.rs` and `lib.rs` (FR-002). The character `◆` stays until phase 3.

## Phase 2: Documents and licences (package B, Story 2, P1)

- [x] T014 [US2] Put the approved text of contracts/licence.md into `LICENSE-BRAND`, `NOTICE` and `README.md` (FR-015, FR-016, FR-018)
- [x] T015 [US2] Change the name in `LICENSE-MIT`, `DISCLAIMER.md`, `ATTRIBUTION.md`, `README.md`, `AGENTS.md`, `docs/architecture.md` and the constitution (version 1.2.1). Correct the text that calls `LICENSE-BRAND` a placeholder.
- [x] T016 [US2] Change the licence identifier in the 42 icon SVG files
- [x] T017 [US2] Change the header in `scripts/third-party-licenses.sh` and run it

## Phase 3: Mark (package C, Story 3, P2)

- [x] T018 [US3] Copy `app-icon.svg`, `mark.svg` and `mark-small.svg` from `mark/` to `assets/brand/` with the licence identifier in the first line. Add a row to `ATTRIBUTION.md`.
- [x] T019 [US3] Make `app_icon()` in `crates/ui-egui/src/scene_tree_icons.rs`, export it from `lib.rs` and use it in `apps/sketchanova/src/main.rs` (R6)
- [x] T020 [US3] Show the mark beside the name in the menu bar and in About, remove `◆`, and change the licence lines in `crates/ui-egui/src/menu_bar.rs` (FR-013)
- [x] T021 [US3] Test: square image, red centre, transparent corner, straight colours, colours of `mark.svg` equal to the theme tokens, accessible name and focus of the menu

## Phase 4: Samples (package D, Story 5, P2)

- [x] T022 [US5] Make `assets/samples/Application mark.sketchanova` with the model functions, as in data-model.md and contracts/mark.md (FR-024, FR-025)
- [x] T023 [US5] Open the start projects in `with_fonts` of `crates/ui-egui/src/lib.rs`. Remove the tab Logo study (FR-020 to FR-023).
- [x] T024 [US5] Give a helper only to the tests that need the content of Mounting plate in the first two tabs
- [x] T025 [US5] Test the geometry of the mark: end points, radii, sweep, middle points, closed contours, agreement with `assets/brand/mark.svg`, the SVG export
- [x] T026 [US5] Test the start projects: sequence, active tab, equality with the files, no path, no unsaved change, each invalid file alone, the two invalid files together
- [x] T027 [US5] Move the old baseline image to `specs/014-element-class-colours/`. Make a new one and update `assets/samples/README.md`.

## Phase 5: Verification

- [x] T028 Independent test and review by a different model family (package E)
- [x] T029 Correct the confirmed findings
- [x] T030 Do the quickstart steps for macOS and write `verification.md` with the open checks
- [x] T031 The user got the application for the test and then requested the merge (SC-004)

## Phase 6: Merge and repository

- [x] T032 Merge locally with `--no-ff`
- [x] T033 [US4] Ask the user, then rename the GitHub repository, change the remote address and push (FR-017, R9)
- [x] T034 [US4] Check the two addresses (SC-006)

## Dependencies

Phase 1 comes first. Phases 2, 3 and 4 need phase 1 and run in this sequence, because they share files or the same package. Phase 5 needs phases 1 to 4. Phase 6 needs the acceptance of the user.

Phase 1 is a complete product with the new name. The user can stop after each phase.
