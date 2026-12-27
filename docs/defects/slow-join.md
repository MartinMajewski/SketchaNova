# Defect record: slow-join · 2026-12-27

The correction of the defect [large-selection](large-selection.md) found this defect. The code is from specification 019.
The intended behaviour comes from specification 022, SC-003: an action needs less than 0.2 s with 10 000 elements.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| Join, Create Profile and Add to Profile were slow with thousands of elements. With small gaps, 10 000 arcs took 10 s. | For each connected point, the join searched the complete lists of points, elements and constraints. A small gap also made a copy of the complete sketch. | One table gives the elements at each point and follows the connections. A grid finds the ends at the same position. The constraints and the points change one time, at the end. | `a_join_of_many_arcs_with_small_gaps_is_fast` |
| With the setting for automatic profiles, a Join of one large outline could stop the window for minutes. | Each selected element followed the complete outline again, before and after the Join. | One pass finds each outline one time. One pass inserts all new profiles. | `a_join_of_many_elements_does_not_stop_the_window` |

`Geometry::move_points` uses the same table and does not copy the sketch.

## Times

Release build, geometry only, 10 000 elements.

| Case | Before | After |
|---|---|---|
| Join, one ring of lines with equal ends | 2212 ms | 12 ms |
| Join, one ring of lines with small gaps | 7617 ms | 17 ms |
| Join, arcs with small gaps | 9852 ms | 22 ms |
| Create Profile from one ring | 2400 ms | 13 ms |
| Automatic profiles, one ring | 3461 ms with only 1 000 lines | 14 ms |
| Automatic profiles, 2 500 squares | not measured | 12 ms |

The full Join command in the app, with 10 000 lines and 2 500 automatic profiles, takes approximately 105 ms.

## Check against the old code

A temporary test compared the old and the new code with 60 000 random sketches and 455 274 results. It used Join, Create Profile, Add to Profile, automatic profiles and `move_points`, with locks, projections, constraints and small gaps. All results and all refusals were identical.

## Remaining risks

- An outline with two free ends at the same position still gets its automatic profile with its own copy of the sketch. This is slow only with more than 1 000 such outlines.
- Create Profile from one selected line of a very long outline searches the sketch for each line of the outline.
