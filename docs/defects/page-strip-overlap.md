# Defect record: page-strip-overlap · 2026-12-27

The verification of specification 020 found this defect. The intended behaviour comes from specification 017, FR-011 and SC-004: at 960 × 600 points, no control overlaps a different control and no control is outside the window.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| At 960 × 600 points with three pages, the coordinates covered the end of the Snap points button. The card went past the edge of the window. | The page strip was one row with pages, zoom, settings and coordinates, without a rule for a small space. The test of the hit areas used only a project with one page and did not examine the coordinates. | [Specification 025](../../specs/025-page-tabs/spec.md) moves the pages to tabs on the layer panel. The settings show only icons. The remaining row, the view bar, always fits. | `hit_areas_are_large_and_separate`, now also with 3 and 30 pages and with the coordinates |
| With many pages, the controls went out of the window at each window size. | The list of the pages had no limit. | The page tabs scroll, and a list shows all pages. | `page_tabs_show_add_and_delete_pages` |

Commit `152120e` was a temporary correction in the page strip. Specification 025 replaced it before the merge.
