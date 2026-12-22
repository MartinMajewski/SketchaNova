# Tasks: Modern interface

**Input**: [plan.md](plan.md), [spec.md](spec.md), [contracts](contracts/), [data-model.md](data-model.md)

Each task includes its unit tests. `[P]` = parallel. All code paths are in `crates/ui-egui/src/`.

## Phase 1: Base

- [x] T001 Prove that the export code has no change since `12546df`, in place of a checksum (SC-005)
- [x] T002 Add the two border roles and the three class colours to the corporate token file
- [x] T003 Copy the values to `theme.rs` and extend the contrast tests (R9)
- [x] T004 Correct the text position in `theme.rs`, with a test of the capital letters (R1, FR-007)

## Phase 2: Story 1, see each control (P1)

- [x] T005 Set the control edges, fills and separators in `theme.rs` (FR-001, FR-002)
- [x] T006 Make `controls.rs` with the checkbox, the main button and the value group (FR-004 to FR-006)
- [x] T007 Use the controls in `properties.rs`, `export.rs`, `page_strip.rs` and the question windows
- [x] T008 Add the card edge in `cards.rs` and the viewport background in `canvas.rs` (FR-003)

## Phase 3: Story 2, hit each control easily (P1)

- [x] T009 Set the text sizes, the spacing and the control heights in `theme.rs` (FR-009, FR-010)
- [x] T010 Change the card padding, the gaps, the bar heights and the card widths in `cards.rs` and `lib.rs`
- [x] T011 Give the icon functions a size parameter in `scene_tree_icons.rs` (R3)
- [x] T012 Change the rows and the hit areas in `layers.rs`, with the current indentation (FR-012)
- [x] T013 Add the section separators and the space in `properties.rs` and `export.rs`
- [x] T014 Change the ribbon sizes and the label rule in `ribbon.rs` (FR-011, R4)

## Phase 4: Story 3, identify commands from their icons (P2)

- [x] T015 Change the categories in `catalogue.rs`, its contract and the notes in specifications 002 and 014 (FR-024 to FR-026)
- [x] T016 Move the saved pins in `ribbon.rs` (FR-027, R5)
- [x] T017 [P] Add the Phosphor files and the drawings, `LICENSE-BRAND`, `NOTICE` and `ATTRIBUTION.md` (FR-014, FR-016)
- [x] T018 Show the contact sheet to the user
- [x] T019 Put the icon names into `catalogue.rs` and the icon table into `scene_tree_icons.rs` (FR-013, R7)
- [x] T020 Use the class colours in the ribbon, the menus and the search (FR-021 to FR-023, FR-028)
- [x] T021 Use the drawn arrows, pins and strip icons (FR-015)

## Phase 5: Story 4, change the interface size (P3)

- [x] T022 Add the three commands to `menu_bar.rs` and to the contract of specification 003 (FR-017)
- [x] T023 Apply, limit and save the size in `lib.rs` (FR-018, R8)

## Phase 6: Verification

- [x] T024 Update `docs/architecture.md` and run the workspace checks
- [ ] T025 (the screenshots are complete; the checks and the acceptance of the user are open) Do the quickstart steps and make the six screenshots (SC-002 to SC-006)
- [x] T026 Record the results in `verification.md`

## Dependencies

- T003 comes before all other code tasks. T011 comes before T019.
- T017 can start at any time. T018 comes before T019.
- Story 4 does not depend on Story 3.
