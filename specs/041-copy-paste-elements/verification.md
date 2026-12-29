# Verification of Copy and Paste

## T009 — 2026-12-29

I checked commit `866fe8d` with the T009 test changes on macOS.
The application code did not change.
I ran the checks in sequence.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 804 passed, 0 failed, 14 ignored |

The UI crate had 496 passes and 4 ignored tests.
The sketch crate had 161 passes and 10 ignored tests.
The other crates had 147 passes.

## Requirements

The test names refer to the workspace test output.
The menu tests use egui events and the macOS menu model.

| Requirement | Check | Test |
|---|---|---|
| FR-001 | Highest selected row | `paste_uses_the_front_selected_row_even_in_another_sketch` |
| FR-002 | Child of one or more profiles | `paste_above_a_child_uses_the_front_profile` |
| FR-003 | First row of the selected sketch | `paste_refusals_keep_the_target_and_allow_a_retry`, `a_paste_clears_the_selected_nodes` |
| FR-004 | First row of the active sketch | `paste_replaces_one_suffix_and_fills_each_gap` |
| FR-005 | Same position | `tree_and_canvas_shortcuts_put_the_copy_above_the_hole`, `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-006 | Independent copy | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-007 | Selection and open target | `paste_refusals_keep_the_target_and_allow_a_retry`, `paste_uses_the_front_selected_row_even_in_another_sketch` |
| FR-008 | One Paste step and Undo | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-009 | Group message | `paste_refusals_keep_the_target_and_allow_a_retry` |
| FR-010 | More than one container | `paste_refusals_keep_the_target_and_allow_a_retry` |
| FR-011 | Refusal and retry | `paste_refusals_keep_the_target_and_allow_a_retry`, `clipboard_refusals_keep_the_clipboard` |
| FR-012 | Plain text on a group | `plain_text_on_a_group_gives_no_message`, `other_text_is_not_geometry` |
| FR-013 | Element and container menus | `clipboard_commands_give_equal_pages`, `clipboard_menus_of_containers_have_only_paste_for_the_clipboard` |
| FR-014 | Empty canvas | `each_shown_shortcut_has_space_between_its_parts` |
| FR-015 | Edit menu order and separator | `menus_agree_with_the_contract`, `each_menu_shortcut_has_a_key_equivalent` |
| FR-016 | Copy and Paste labels | `clipboard_commands_give_equal_pages`, `menus_agree_with_the_contract` |
| FR-017 | Shortcuts and equal results | `clipboard_commands_give_equal_pages`, `clipboard_system_undo_waits_for_paste`, `each_shown_shortcut_has_space_between_its_parts` |
| FR-018 | Disabled commands and reasons | `clipboard_refusals_keep_the_clipboard` |
| FR-019 | Text field in both modes | `clipboard_shortcuts_stay_in_the_name_field_in_both_modes` |
| FR-020 | One canvas entry and Copy in Arrange | `each_text_has_space_to_the_edge_of_its_control`, `sketching_has_the_tabs_and_categories_of_fr_004` |
| FR-021 | Profile and new children | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-022 | Sequence, fill, hole, common points and constraints | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-023 | Profile and child names | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-024 | Only the profile selected | `a_pasted_profile_is_the_only_selection_and_is_ready_for_commands` |
| FR-025 | Lowest number that is free on the page | `paste_replaces_one_suffix_and_fills_each_gap`, `paste_numbers_the_copies_across_the_page` |
| FR-026 | Replace the suffix | `paste_replaces_one_suffix_and_fills_each_gap` |
| FR-027 | New identities and project validation | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-028 | Equal names and references | `paste_keeps_the_profile_hole_and_dimensions_in_one_step` |
| FR-029 | Constraint type, value, position and references | `paste_keeps_the_profile_hole_and_dimensions_in_one_step`, `a_paste_keeps_dimensions` |

## Definition of done

| Item | Check | Test |
|---|---|---|
| 1 | Tree selection and paste above the source | `tree_and_canvas_shortcuts_put_the_copy_above_the_hole` |
| 2 | Paste above another element | `paste_uses_the_front_selected_row_even_in_another_sketch` |
| 3 | Paste into a selected sketch | `paste_refusals_keep_the_target_and_allow_a_retry` |
| 4 | Group refusal and retry | `paste_refusals_keep_the_target_and_allow_a_retry` |
| 5 | Canvas selection and paste above the source | `tree_and_canvas_shortcuts_put_the_copy_above_the_hole` |
| 6 | Both context menus and shortcuts | `clipboard_commands_give_equal_pages` |
| 7 | Edit menu | `menus_agree_with_the_contract`, `clipboard_commands_give_equal_pages` |

## Changes to existing tests

- `each_text_has_space_to_the_edge_of_its_control` counts one Copy entry in the canvas menu.
- `each_shown_shortcut_has_space_between_its_parts` uses the new Copy and Paste labels.
- `paste_and_draw_keep_unique_names_after_delete_and_undo` checks the numbered suffixes.
- `menus_agree_with_the_contract` checks the separator and the new Edit menu entries.
- `only_these_commands_have_an_action` includes Copy and Paste.
- `shortcuts_are_unique_and_not_reserved` and `each_menu_shortcut_has_a_key_equivalent` expect 14 shortcuts.
- The layer tree test panel checks the Delete result of the context menu.
- T009 added a check for Copy in Arrange to `sketching_has_the_tabs_and_categories_of_fr_004`.
- T009 added project validation and an equal-name case to `paste_keeps_the_profile_hole_and_dimensions_in_one_step`.

T009 added two tests.
The first checks the absence of a message for plain text on a group.
The second selects Hole 6 in the tree and on the canvas in separate runs.
It checks the row, the name, the selection, the point identity and the position after Paste.

## Offscreen pictures

I used an in-memory copy of [Flange 01](../../assets/samples/README.md) for each picture.
A temporary CPU rasterizer drew the meshes and textures from real `SketchApp` frames at one pixel per point.
I kept the rasterizer outside the repository.
I inspected all six pictures at reduced size.
The pictures have 1440 × 900 pixels unless specified.

- [Tree context menu](evidence/tree.png) shows Copy and Paste for Hole 6.
- [Canvas context menu](evidence/canvas.png) shows one Copy entry and Paste after a scroll.
- [Edit menu](evidence/edit.png) shows Copy and Paste below the separator.
- [Group message](evidence/group.png) and [group message at 960 × 600](evidence/small.png) show the complete message and the OK button.
- [Composed profile](evidence/profile.png) shows the selected Profile 1-copy1 above Profile 1. I made the profile from the three circles in the Profile sketch.

## Limits

I did not open a native window or use the system clipboard.
I did not operate the real macOS menu.
I did not build for Windows or Linux.
The tests compare the four command paths on the same selection.
I did not repeat each target case with each native menu.

## T010 — Numbers across the page, 2026-12-29

The user tested build 2 and asked for one series of numbers on each page.
The new test pastes one profile into three sketches of a page and into a different page. Two of the sketches are in a group.
The numbers are 1, 2 and 3 on the first page, and 1 on the other page.
The format check and Clippy passed. The workspace had 805 passed, 0 failed and 14 ignored tests.
The pictures did not change.

## Delivery, 2026-12-29

The delivered code is the code of commit `9838684`. The later commit changes only documents.
The branch contains the Arc tool (specification 040).

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass |
| `cargo test --workspace --locked` | 805 passed, 0 failed, 14 ignored |
| The 14 ignored tests in a release build | 14 passed, 0 failed |
| `scripts/third-party-licenses.sh --check` | Pass |

The user tested build 3 (0.1.0-20261229091540), reported that it operates correctly, and approved the merge.
The user did not report a separate result for the menu mode System. Windows and Linux builds are not tested.
