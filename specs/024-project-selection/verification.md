# Verification: Select geometry for a projection in the layer tree · 2026-12-23

I used macOS on Apple silicon at 2×.
A temporary test program outside the repository opened the application with Flange 01. It sent the input only to its own window and made the screenshots.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 480 tests pass, 310 of them in `sketchanova-ui-egui` |
| Format, Clippy with warnings as errors | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001 and SC-002, two clicks and one key | Pass: test `the_project_tool_takes_geometry_from_the_tree_and_the_canvas`. The unit test `clicks_replace_add_and_remove` covers the click on a group. |
| SC-003, two sketches in one step | Pass: the same test, with one Undo |
| SC-004, the same choice in the three places | Pass: the tree, the canvas and the panel read the same value |
| SC-005, 10 000 candidates, less than 0.2 s | Pass: 0.15 s in a release build, test `project_tool_time` |
| Quickstart in the real window | Steps 1, 3, 6 to 9 and 11 to 13 pass in part or in full. Automatic tests cover steps 2, 4, 5 and 10. |

## User test

The user tested step 2 and asked for three changes: FR-019 to FR-022. The user then asked to continue.

## Independent review

An Orca worker with the configured model Gemini 4 Neon reviewed commit `cd28e34`. Orca did not report the model that ran.

| Finding | Severity | Result |
|---|---|---|
| F-01, P-01: points of projected geometry were still candidates | Major | Corrected, with a test |
| F-02: a range after a gap selected all of an open parent | Major | Corrected, with a test |
| F-03: a click on one of many selected parents closed it | Major | Corrected, with a test |
| F-04: Clear kept the start of the range | Major | Corrected, with a test |
| F-05: a click on the canvas did not agree with the next range | Major | Corrected, with a test |
| F-06: the tree did not scroll back after Esc or a tab change | Major | Corrected, with a test |
| F-07: the panel counted a point and its element | Major | Corrected, with a test |
| F-08: a key could not open a row during the pointer display | Minor | Corrected, with a test |
| F-09: the keyboard lost its place after a removal | Minor | Corrected, with a test |
| F-10: a focus in each card made a large tree slow | Minor | Corrected for the other cards. See "Known limits". |
| F-11: a tooltip could name a hidden element | Minor | Corrected in the code. No own test. |
| F-12: a hidden element shows while the search is open | Minor | No change. The pointer is on its row, so FR-022 applies. |
| P-02: a projection cleared the normal selection | Minor | Corrected in the code. No own test. |

## Screenshots

1. [The pointer on the canvas opens the tree](evidence/1-pointer-on-canvas.webp)
2. [A part of a sketch, and the target](evidence/2-part-of-a-sketch.webp)
3. [The check mark becomes a red X](evidence/3-check-mark.webp)
4. [A hidden element under the pointer](evidence/4-hidden-element.webp)

## Known limits

- With assistive technology, a focus in the layer tree or a Rename field, the tree draws all rows. With 10 000 rows, each frame then needs more time.
- If only a point is selected, its sketch shows no mark in the tree. The canvas and the panel show the point.

## Open checks

- A screen reader, a display at 1×, Windows and Linux.
- No independent worker examined the corrections of the review.
