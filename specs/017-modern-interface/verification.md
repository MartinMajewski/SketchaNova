# Verification: Modern interface · 2026-12-22

I used macOS on Apple silicon at 2×.
A temporary test setup outside the repository opened the application with Flange 01, sent the clicks and made the screenshots.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 294 tests pass, 199 of them in `sketchcraft-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, contrast | Pass: tests `control_contrast` and `a_dark_colour_has_a_visible_edge` |
| SC-002 and SC-004, hit areas and overlap | Pass at 960 × 600 and 1440 × 900 points: test `hit_areas_are_large_and_separate` |
| SC-003, drawn icons | Pass for 83 commands and 2 workspaces: tests `icons_agree_with_the_contract` and `each_workspace_button_has_its_icon` |
| SC-005, export | Pass by source comparison. `geom`, `sketch`, `doc` and `io` have no change since `12546df`. In `export.rs`, only the look of the panel changed. |
| SC-007, one location | Pass: the catalogue tests |
| Saved pins | Pass: test `saved_pins_go_with_their_commands` |
| Interface size | Pass: 80 % and the limit of 150 % at 1440 × 900 in the application. The keys and the restart have a test. |

## Problems that this verification found

| Problem | Correction |
|---|---|
| At 960 × 600, the ribbon was 31 points wider than the window. The test did not see it. | The width calculation uses the real button width. The test examines the full control. |
| A pinned and an unpinned command looked almost the same. | A pinned command has a filled pin. |
| The swatch of a dark stroke colour was not visible on the card. | The swatch has the control edge. |
| After a restart at 150 %, the minimum window would be 1440 points wide. | The application corrects the minimum window size. |

## Changes after the first user test

| Report of the user | Change |
|---|---|
| The layer tree of the 01.5 study is better, with the count at the right end. | The rows agree with the study: pills in one column, controls with no gap, round corners, upright group names. Test `pills_are_at_the_right_end_of_the_row`. |
| Some ribbon icons are grey, for example Dimension. | "Coming later" and disabled icons keep their class colour with less strength. Tests `a_state_colour_has_priority_over_the_class_colour` and `control_contrast`. |

## Differences from the plan

- The ribbon card is approximately 158 points high. The plan estimated less.
- At 960 points, only Draw shows its icons. The other four categories are one button each.

## Screenshots for the user (SC-006)

The user tested the application, requested two changes, and then requested the merge on 2026-12-22.

1. [Sketch tab with a selected element](evidence/1-sketch-selection.webp)
2. [Arrange menu](evidence/2-arrange-menu.webp)
3. [SVG export](evidence/3-svg-export.webp)
4. [Search results](evidence/4-search.webp)
5. [Analyse tab with a layer group](evidence/5-analyse.webp)
6. [Sketch tab at 960 × 600](evidence/6-sketch-960x600.webp)

## Open checks

- A restart of the real application with a changed interface size.
- A resize of the real window with a large interface size.
- The monochrome screen, a display at 1×, Windows and Linux.
