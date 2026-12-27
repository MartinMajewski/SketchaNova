# Defect record: page-strip-overlap · 2026-12-27

The verification of specification 020 found this defect. The intended behaviour comes from specification 017, FR-011 and SC-004: at 960 × 600 points, no control overlaps a different control and no control is outside the window.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| At 960 × 600 points with three pages, the coordinates covered the end of the Snap points button. The card went past the edge of the window. | The page strip was one row without a rule for a small space. The test of the hit areas used only a project with one page and did not examine the coordinates. | If the space is too small, the word "Pages" and the labels of Grid, Snap grid and Snap points go away. Each icon keeps its label as a tooltip and as its accessible name. | `hit_areas_are_large_and_separate`, now also with 3 and 30 pages and with the coordinates |
| With many pages, the controls went out of the window at each window size. | The list of the pages had no limit. | Only the pages scroll. The Add page button stays visible. A new active page scrolls into view. | `a_new_active_page_scrolls_into_view_before_the_grid_setting` |

The coordinates always keep the space for a usual position (X -1000.00, Y -1000.00).

## Remaining risks

- The strip uses the widths of the last frame. After a change of the window size, one frame can show the old layout.
- The page list has no scroll bar. A cut page name at its edge shows that there are more pages.
