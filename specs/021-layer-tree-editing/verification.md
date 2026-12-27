# Verification: Edit items in the layer tree · 2026-12-23

I used macOS on Apple silicon at 2×.
A temporary test program outside the repository opened the application with Flange 01. It sent the input only to its own window and made the screenshots.
The code is from commit `c5faaa5`. The screenshots are from commit `0b1a0bc`, before the corrections of the review.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 414 tests pass, 255 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, ten elements with two clicks | Pass: test `shift_selects_a_range_of_elements_from_the_anchor`, screenshot 1 |
| SC-002, number of clicks for a deletion | Pass: test `the_delete_key_deletes_the_selection_and_asks_for_larger_deletions`, screenshots 2 and 3 |
| SC-003, 1 000 random deletions | Pass: test `random_deletions_give_valid_files` |
| SC-004, the same name in both places | Pass: test `rename_in_the_tree_changes_both_places_and_esc_restores`, screenshot 4 |
| SC-005, canvas width at the minimum window size | Pass: test `the_layers_width_has_limits_and_keeps_space_for_the_canvas` |
| SC-006, a refusal or a cancel changes nothing | Pass: tests `a_refusal_gives_its_reason`, `a_refused_deletion_gives_the_reason_and_changes_nothing` and `the_warning_keeps_its_items` |
| FR-003, gaps in the selection | Pass: test `a_range_keeps_the_gaps_of_the_selection` |
| FR-023, width after a restart | Pass: test `a_drag_of_the_card_edge_sets_the_width_and_leaves_the_canvas`, screenshot 5 |

## Independent review

An Orca worker with the configured model Gemini 4 Neon reviewed commit `0b1a0bc` on 2026-12-23. Orca did not report the model that ran.
The worker proved each finding with an experiment. It found no invalid page and no panic path.

| Finding | Severity | Correction |
|---|---|---|
| A lock did not protect a projection from Delete and Remove Projection. | Critical | `Page::remove_projection` checks the locks. The button is disabled. |
| Backspace immediately after Rename deleted the item. | Critical | The key waits while a name edit is active. |
| A drag of a row continued behind the warning, and the warning read the selection again. | Major | The drag stops. The warning keeps its items. |
| The key deleted items while the search was open. | Major | The key uses the same condition as the canvas. |
| The deletion was slow with 10 000 elements. | Major | One pass over the elements: 0.5 ms for the check (before: 50 ms) and 3 ms for the deletion (before: 69 ms). |
| A paste kept the selected groups and layers. | Minor | The paste clears them. |
| Some warnings had a wrong number or an unclear text. | Minor | The contract contains the new texts. |

## Screenshots

1. [Selection with a range](evidence/1-selection-with-range.webp)
2. [Context menu](evidence/2-context-menu.webp)
3. [Warning](evidence/3-warning.webp)
4. [Rename in both places](evidence/4-rename.webp)
5. [Width of the card](evidence/5-card-width.webp)

## Known limits

- With 10 000 selected elements, one frame takes approximately 2.7 s in a release build. The control points and the check of the commands search the full lists. This code is older than this feature, but a Shift range makes such a selection easy. An index of the points and elements is necessary. Corrected on 2026-12-23: `docs/defects/large-selection.md`.
- In a small window, Delete is visible in the canvas menu only after a scroll.

## Open checks

- A screen reader, a display at 1×, Windows and Linux.
