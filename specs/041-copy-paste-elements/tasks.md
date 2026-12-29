# Tasks: Copy and paste of sketch elements

Paths start at the repository root. The decisions are in [plan.md](plan.md).
Do the tasks in sequence. Each file has one writer at a time.

## Phase 1 — Target, position and names (US1, US2, US3)

**Test**: DoD items 1 to 5 operate with the shortcuts.

- [x] T001 [US1] [US3] In `crates/ui-egui/src/lib.rs`, add `paste_target` and use it in `paste_into` (plan decisions 1, 2 and 4). Test each target and each refusal: the project, the selection and the ids stay equal, and the next paste of the same text operates.
- [x] T002 [US1] In `paste_into`, move the new block above the anchor, set the active sketch, open the parents and scroll to the first new row (decisions 3 and 5). Test the positions, two or more selected elements, parts of one and of two profiles, and a projected anchor.
- [x] T003 [US2] In `paste_into`, give names to the complete new block with the "-copy" rule (decisions 6 to 8). Test two pastes, the copy of a copy, a profile with its children, a different sketch and a suffix with a very large number. Change the present tests of the old rule.
- [x] T004 [US1] [US2] Test the identities, the constraints, a dimension with its position, the fill, a hole, the child sequence, the independence of the copy and one Undo (decision 9).

## Phase 2 — Menus (US4)

**Test**: DoD items 6 and 7 operate, and all locations give equal projects.

- [x] T005 [US4] In `crates/ui-egui/src/menu_bar.rs`, `lib.rs` and `specs/003-main-menu/contracts/menu-bar.md`, add Copy and Paste to the Edit menu, with the reason for a disabled Copy (decisions 10 and 11).
- [x] T006 [US4] In `crates/ui-egui/src/macos_menu.rs`, add the keys, the rule for text fields and the sequence after a paste event (decision 13). Test them with the present fake host.
- [x] T007 [US4] In `crates/ui-egui/src/lib.rs`, `canvas.rs` and `layers.rs`, add the common helper and the entries of the two context menus. Leave out the planned ribbon command Copy in the canvas menu (decisions 14 and 15). Test that all locations give equal projects.
- [x] T008 Update `docs/architecture.md` and the references in specifications 004, 022 and 037.

## Correction after test build 2

- [x] T010 [US1] In `paste_into`, look for the free number in all sketches of the page (FR-025). Test two sketches, a sketch in a group, a profile and a different page.

## Phase 3 — Verification

- [x] T009 Run all checks and the checks in the app from the plan. Write the results, the screenshots and the limits in `specs/041-copy-paste-elements/verification.md`.
