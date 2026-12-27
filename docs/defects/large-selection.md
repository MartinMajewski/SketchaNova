# Defect record: large-selection · 2026-12-23

The verification of specification 021 found this defect. The code is older than that specification.
The intended behaviour comes from specification 022, SC-003: an action needs less than 0.2 s with 10 000 elements.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| With 10 000 selected elements, each frame took 5 to 7 s. The window did not react. | The control points, the lock check, the command check and the marks of open ends searched the complete lists for each selected element. | `Geometry::index` makes one temporary index for each check. It borrows the sketch, so it cannot be out of date. | `a_large_selection_does_not_stop_the_window`, `the_index_gives_the_same_answers_as_a_search` |
| With an open sketch of 10 000 elements, each frame took 0.07 to 0.11 s, also with one selected element. | Each row of the layer tree searched for its element. | One pass gives the positions of all elements. | `large_selection_time` (release build) |
| A selected profile with 10 000 edges took 0.24 s for each frame. | The outline and the properties panel searched for each edge. | One pass over the elements. | `large_selection_time` (release build) |

## Times

One frame in a release build with 10 000 lines, without the time of the graphics card. The computer had a high load from other programs, so the new times are a range of four or five runs.

| Case | Before | After |
|---|---|---|
| All selected, closed sketch | 7496 ms | 11 to 26 ms |
| All selected, open sketch | 5410 ms | 30 to 103 ms |
| One selected, closed sketch | 2.6 ms | 3.0 to 3.2 ms |
| One selected, open sketch | 109 ms | 16 to 26 ms |
| One profile with 10 000 edges | 240 ms | 22 to 87 ms |

## Remaining risks

- Join with thousands of elements stays slow: 3 000 lines take approximately 2.4 s one time. This time did not change. Join moves and checks the complete sketch for each connection.
- If a sketch has a locked or projected point, thousands of arcs on one shared centre point are slow.
- With assistive technology, a focus in the layer tree or a Rename field, the tree draws all rows (specification 024).
