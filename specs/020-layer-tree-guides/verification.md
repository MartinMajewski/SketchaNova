# Verification: Layer tree guide lines and row actions · 2026-12-23

I used macOS on Apple silicon at 2×.
A temporary test program outside the repository opened the application with its samples. It sent the clicks only to its own window and made the screenshots.
The code is from commit `3ff8476`.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 390 tests pass, 235 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, lines for four levels | Pass: test `each_open_parent_has_one_guide_line_in_its_class_colour`, screenshot 4 |
| SC-002, one click opens and selects | Pass: test `a_click_selects_and_opens_and_a_second_click_closes`, screenshot 1 |
| SC-003, four click cases for each parent type | Pass: the same test |
| SC-004, controls at the minimum window size | Pass: test `deep_rows_keep_their_controls` with nine levels, screenshot 6 |
| SC-005, drag tests of specifications 011 and 019 | Pass with the new grip position |
| SC-006, contrast of 3:1 | Pass: test `class_contrast` |
| FR-010, drop depth | Pass: test `a_vertical_drag_keeps_the_depth_and_a_left_drag_leaves_the_group`, screenshots 2 and 3 |
| FR-016 and FR-018, keyboard and open state | Pass: test `the_keyboard_opens_and_closes_and_the_row_reports_its_state` |
| FR-017, active tools | Pass: tests `a_blocked_selection_still_opens_groups_and_layers` and `only_a_layer_name_can_choose_a_source_during_a_layer_tool` |
| FR-019, project file | Pass: `geom`, `sketch`, `doc` and `io` have no change since `91a2990` |

## Problems that the tests found

| Problem | Correction |
|---|---|
| A click on an empty layer marked it as open. | An empty parent only becomes selected (FR-014). |
| A drop ignored the horizontal movement, because egui clears the press position at the release. | `LayerDrag` keeps the start position. |

## Screenshots

1. [Parallel lines in Flange 01](evidence/1-parallel-lines.webp)
2. [A vertical drag keeps the depth](evidence/2-drag-keeps-the-depth.webp)
3. [A drag to the left selects the outer level](evidence/3-drag-to-the-outer-level.webp)
4. [Four levels in Structure sample](evidence/4-four-levels.webp)
5. [The line of a profile](evidence/5-profile.webp)
6. [Four levels at 960 × 600](evidence/6-minimum-window.webp)

## Known points

- At 960 × 600, the coordinates in the page strip cover the end of the Snap points button. This feature does not change the page strip. Corrected on 2026-12-27: `docs/defects/page-strip-overlap.md`.
- The baseline picture in `assets/samples/` shows the interface of specification 018.

## Open checks

- The Project and Insert from Sketch tools have automated tests, but no test in the real window.
- A screen reader, a display at 1×, Windows and Linux.
