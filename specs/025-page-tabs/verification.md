# Verification: Page tabs on the layer panel and clear snap icons · 2026-12-27

I used macOS on Apple silicon at 2×. A temporary test program opened the application with its samples. It sent the clicks only to its own window and made the screenshots.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 490 tests pass, 317 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, one or two clicks to each page | Pass: test `page_tabs_show_add_and_delete_pages` with 20 pages |
| SC-002, no overlap | Pass: test `hit_areas_are_large_and_separate` with 1, 3 and 30 pages at both window sizes, with numbers in the coordinates |
| SC-003, height of the layer tree | Pass: the tabs need 34 points |
| Quickstart in the real window | Steps 1, 2, 3 and 8, the question of step 5 and the add buttons of step 5a pass before the review. Automatic tests cover steps 5, 6, 7 and 9, and the list of step 4. |
| Second user test in the real window | Pass: the page menu, Rename on a tab, and the menus of the tree and of the canvas ([1](evidence/1-page-menu.webp), [2](evidence/2-rename-field.webp), [3](evidence/3-tree-menu.webp), [4](evidence/4-delete-question.webp)) |
| SC-004, difference of the snap icons | The user selected the icons from pictures at 18 points at 2×. A test at 1× with a different person is open. |

## User test

The first user test gave six findings: FR-005a to FR-005d, FR-009a and FR-009b. They are corrected. The user then asked to continue.

The second user test gave two findings. The X was too near to the page name for a control that the user clicks often, and the menu entries looked like labels. An arrow with the menu Rename and Delete replaces the X (FR-005a, FR-005e), and all context menus have entries with a frame (FR-005d).

## Independent review

The review is older than the second user test. Its findings 2, 5, 7 and 8 are about the X. The same rules apply to the arrow now.

An Orca worker with the model GPT-6.3 Astra reviewed commit `82fcbd6`. It found 14 problems. All are corrected.

| Finding | Severity | Result |
|---|---|---|
| 1: after a fast change of the project tab, Delete removed a page of the other project | High | Corrected. The question keeps the project and the page. If one of them changes, the question closes. |
| 2: a disabled X changed the page during Insert from Sketch | Medium | Corrected. The X and the name are separate parts. |
| 3: a very long name moved the buttons of the question out of the window | Medium | Corrected. The text of each question scrolls. |
| 4: a grid point below the tabs hid the pointer | Medium | Corrected |
| 5: the keyboard focus went to an X that was not visible | Medium | Corrected |
| 6: a very short name gave a small hit area | Low | Corrected, 28 points or more |
| 7: a longer name moved the X out of the visible part | Low | Corrected |
| 8: each X had the same accessible name | Low | Corrected, the name contains the page. No test reads it. |
| 9: Add group could overflow the ID counter | Low | Corrected |
| 10, 11: tests that did not find deliberate defects | Low | Corrected. I removed each correction of the findings 1 to 7 for a short time, and a test then failed. |
| 12, 13: old statements in the documents, wrong number of icons | Low | Corrected |
| 14: differences from the plan | Low | See below |

The better test for finding 11 also found an older defect: at 960 × 600 points, the lowest buttons of the SVG export panel were below the view bar. The content of the tool panels scrolls now.

## Differences from the plan

- The tab module divides the space of the layer card. `cards.rs` does not change.
- Each name is measured two times for each frame. egui keeps the text layout, so the cost is small. I did not measure it.
- The user test added a function in `doc` (L2), `Page::add_group`.

## Not checked

- The corrections of the review in the real window. Automatic tests cover them.
- Some picture runs of the test program in the background stopped at their time limit. Repeated runs of the same clicks ended normally (12 and 7 runs), and the automatic tests with the same clicks pass. The cause is not known. Look for a window that does not react in the user test.
- Windows and Linux, a screen reader, a physical trackpad
- The hit area test compares controls only in the same card
- Names from right to left: the width is correct, but nobody examined the display
- The independent reviewer did not examine the corrections and the page menu
