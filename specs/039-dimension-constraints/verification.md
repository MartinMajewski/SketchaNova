# Verification: Dimension constraints

## Phase 1 — Solver and model (2026-12-28)

Computer: Apple M4 Max (Mac16,9). The load average was between 5 and 8 during the measurements.

### Checks

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 714 tests pass, 0 fail (before phase 1: 696) |
| Ignored tests of `sketchanova-sketch` in a release build | 9 pass, 0 fail |

`Cargo.lock` did not change. The interface has no new part in this phase, thus there is no screenshot.

### SC-001: random sketches

Command: `cargo test --release -p sketchanova-sketch ten_thousand_sketches -- --ignored --nocapture`

The test has 10,000 sketches. Each sketch has three connected lines, a circle and an arc.
Some sketches have axis constraints, a locked line or a projected point.
The test adds up to three dimensions, changes up to two values and makes three drags.

| Result | Count |
|---|---|
| Dimensions added | 26,115 |
| Values changed | 17,835 |
| Additions and changes refused | 6,024 |
| Drags accepted | 27,740 |

The result is a pass. After each accepted command, these conditions are true:

- All earlier active constraints are satisfied in the limits of FR-002.
- The new or changed dimension is satisfied.
- Each element is valid.
- A distance to a line and an angle keep their side.

After each refusal, the sketch and the next id are equal to the values before the command.
`cargo test` runs the same test with 200 sketches.

Limits of the test:

- The test does not examine if a refused value was possible.
- The sketches are small.

### SC-002: drag with 50 dimensions

Command: `cargo test --release -p sketchanova-sketch drag_with_50 -- --ignored --nocapture`

The sketch has 100 connected lines and 100 constraints. Of these, 50 are length dimensions.
The other 50 are horizontal constraints (variant A) or right angle constraints (variant B).
Each measurement has 60 drag steps through `drag_control`. The limit for one step is 16.7 ms.

| Variant | Dragged point | Mean | Worst |
|---|---|---|---|
| A | first | 0.67 ms | 0.89 ms |
| A | middle | 0.67 ms | 1.27 ms |
| A | last | 0.64 ms | 1.15 ms |
| B | first | 2.47 ms | 2.87 ms |
| B | middle | 3.14 ms | 4.11 ms |
| B | last | 2.98 ms | 3.47 ms |

The result is a pass. The times do not include the drawing of the canvas.

A temporary test (not in the repository) also measured single commands in this sketch.
An accepted addition or change took less than 10 ms. A refused angle took 40 ms.

### Present tests with a new expected value

| Test | Change | Reason |
|---|---|---|
| `constraint::tests::reference_table_rows` | Distance now accepts a line and then a point. | Plan decision 9 |
| `index::tests::counts_match_properties_for_shared_points_and_multiple_references` | The line has 5 constraints without effect, not 7. | FR-001: Distance, Radius and Angle have an effect. |
| `constraint_list::tests::a_circle_shows_the_value_and_the_state` | The state is "Satisfied", not "No effect yet". | FR-001 |

### Present tests that failed because a stored dimension has an effect

These tests pass without a change. The code was corrected.

| Test | Cause | Correction |
|---|---|---|
| `sample::tests::mounting_plate_fillet_drag_keeps_edges_joined` | A drag left an error of 2 × 10⁻⁸ mm at the arc end. | A drag with dimensions makes a second correction. |
| `sample::tests::mounting_plate_right_edge_drag_keeps_the_fillet_joined` | The same | The same |
| `connect::tests::join_refuses_without_a_change` | The refusal of Join gave a different text. | Join again names the constraint that does not permit the connection. |

In the sample Mounting plate, the width of 200 mm and the radius of 20 mm now control the geometry.
A drag of the right edge or of the fillet thus also moves the left side.

### Known limits

- A distance from a line to the end point of a parallel line moves that complete line.
  The stored parts do not show if the user chose the point or the line.
- `dimension_of` can give the value 0, for example for two lines on one infinite line.
  The interface (phase 3) must refuse this choice and give the reason.
- The project file does not yet have its new format version (phase 2).
  No command of the app writes a position before that phase.

### Deviations from the plan

No result contradicts `spec.md`. These points go beyond the text of `plan.md`:

1. A drag in a part with a dimension makes a second correction. It holds the dragged coordinates.
2. The search for a conflict uses the same movement as the command for the open dimension.
3. A dimension that was "Not satisfied" before a change of a projection source stays without an effect.
4. Join names a dimension that does not permit the connection.
5. `set_dimension` and `place_dimension` refuse a dimension with a locked element (FR-018).
   `add_dimension` accepts a locked element, which then does not move.
6. `dimension.rs` also has `shown_value`, `stored_value` and `dimension_place` for phase 3.
7. An angle of parallel lines has no intersection. Its layout uses the start of the second line.
8. The distance of a dimension without a stored position is 8 mm.

### Open items for later phases

- Phase 2 must check that only a dimension has `place` (T008).
- Phase 2 must add format 5 and clipboard 4 (T009). The field `place` is already in the model.
- Phase 3 must use the errors of `add_dimension` and `set_dimension` in the field and the list.

## Phase 2 — File format and page commands (2026-12-28)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 723 tests pass, 0 fail (after phase 1: 714) |

`Cargo.lock` did not change. There is no new part in the interface.

The tests show these results:

- Files of formats 1 to 4 and clipboard texts of versions 1 to 3 open. The present fixtures did not change.
- A file of format 4 opens with equal data. Clipboard version 3 is read without a conversion.
- `format-5-sample.json` opens with five satisfied dimensions. Save and open keep values and positions.
- Paste and the move to a different sketch keep values and positions.
- A newer file still gives the message with the two version numbers.
- A position that is not finite, or on a constraint without a value, is refused.

The page commands are `add_dimension`, `set_dimension` and `move_dimension`.
They refuse a hidden or locked sketch.

One addition to the plan: the clipboard reader also refuses a position on a constraint without a value.
Without this check, a paste can make a project that does not open again.

A file of format 4 now counts as an older format. The app thus asks before it saves over such a file.
The sample Flange 01 has format 3 and did not change.

## Phase 3 — Interface (2026-12-28)

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 743 tests pass, 0 fail, 13 ignored (after phase 2: 723) |
| `scripts/third-party-licenses.sh --check` | Pass |
| `cargo build --release -p sketchanova` | Pass, copy in `target/sketchanova-039-test1` |

`Cargo.lock` did not change. `crates/sketch` and `crates/doc` did not change in this phase.

The tests in `crates/ui-egui/src/tests/dimension.rs` send pointer and key events to the app. They show these results:

- Each command works by clicks and by selection, and permits only its types (FR-004 to FR-007).
- Escape and a right-click go back one level. The next Escape stops the tool.
- A choice with the value 0 and a bad value give the reason.
- The field accepts a comma, uses the display unit and keeps an unchanged value.
- A click outside confirms or discards. It chooses no geometry.
- Keys do not change the drawing while the field is open. A change below the field closes it.
- A refused value shows the warning. The cause shows and blinks without a selection.
- A dimension replaces the symbol and the automatic label.
- A double-click and a drag of the text operate. A locked sketch or element gives the lock reaction.
- The number field of the constraint list makes one step for one drag or one text.
- The SVG export does not change if the sketch has a dimension.

### Pictures

A temporary CPU rasterizer drew the egui meshes and textures offscreen at 1280 × 800 points (1.5 pixels per point).
The app did not open a window. The temporary code is not in the repository. The sketches are small test sketches.

- [Length, diameter, arc radius, angle and point-to-line distance](evidence/types.png)
- [Preview of the supplement of an angle](evidence/supplement-preview.png)
- [Open field](evidence/field.png)
- [Bad text with the reason](evidence/field-reason.png)
- [Refusal with the visible cause](evidence/refusal.png)
- [Constraint list with value fields](evidence/list.png)

The pictures do not show native GPU output. They do not show the build number of the release build.
The pictures for 960 × 600 and 1440 × 900 points are in the section of the review corrections.

### Present tests with a new expected value

| Test | Change | Reason |
|---|---|---|
| `glossary::tests::the_window_and_the_file_have_the_same_terms` | 29 terms, not 27. | Terms Dimension and Automatic label |
| `glossary::tests::all_terms_are_in_a_small_window_and_esc_closes_it` | The large window has a height of 1300 points, not 1200. | The two new terms. A smaller window scrolls (specification 023). |

Two present tests changed only their setup, because a control point drag now has the field `grab`.

### Deviations and limits

1. The value field is a transparent modal card. It takes each click outside, also a click on the ribbon or the layer tree.
2. In the constraint list, a drag of a number applies each movement. The history makes one step at the release.
3. The tooltip in the constraint list starts with the type and the value of the canvas text (corrected in T018).
4. A dimension text can overlap a constraint symbol or a different dimension text. The user can drag the text.
5. The text uses 5 points at the sides and 2 points at the top and bottom, as the automatic label does.

### Corrections after the examination of phase 3

| Defect | Correction |
|---|---|
| During the placement, the tool badge covered the value. `evidence/supplement-preview.png` still shows this. | The badge and the cross do not show while the value is at the pointer. |
| The test for a text under the pointer made a new index of the sketch in each frame. | It uses the present index, and it does nothing without dimensions. |

The regression test `the_tool_badge_does_not_cover_the_value_at_the_pointer` fails without the correction.

## Corrections after the independent review (T018, 2026-12-28)

Each defect had a failing test before the correction, except M7. M7 is a speed defect and has a measurement.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 753 tests pass, 0 fail, 13 ignored |
| Ignored tests of `sketchanova-sketch` in a release build | 9 pass, 0 fail |
| `scripts/third-party-licenses.sh --check` | Pass |
| `cargo build --release -p sketchanova --target-dir target/rel` | Pass, build 0.1.0-20261228192744, copy in `target/sketchanova-039-test3` |

`Cargo.lock` did not change.

### Findings and corrections

| Finding | Defect | Correction |
|---|---|---|
| I1 | A large change folded a parallelogram onto its other solution. | A large change goes in steps first (plan decision 5). |
| M1 | Exactly straight links refused a possible distance. | If all attempts fail, one more attempt starts with a small fixed movement. |
| M2 | The list field ignored a decimal comma and a bad text. | The list and the canvas field use one parser. A bad text gives the reason. |
| M3 | The list field ignored a small change. | The list field compares the text with the start text. |
| M4 | The list field did not apply the value of a dimension that is "Not satisfied". | A confirmation applies it. |
| M5 | A dimension that is "Not satisfied" hid the automatic label. | Only a satisfied dimension hides it. |
| M6 | The tooltip and the delete question showed a different value. | They show the canvas text. The exact value has no fixed number of decimals. |
| M7 | The search and the layout were slow in large sketches. | The distance test comes first. The layout uses the sketch index, one time for each picture. |
| M8 | Join named a dimension that had no effect. | Join names a dimension only if it is active and the connection is possible without it. |
| S2 | A dimension in the dark phase of its blink took pointer input. | It takes no pointer input, also for the press that closes the warning. |

S1 was not accepted and did not change. New tests also cover FR-015 and SC-005 (a temporary copy of Flange 01).

### I1: experiments for the step limits

A temporary test (not in the repository) changed angles of random parallelograms.
A fold shows if the two diagonals do not have one middle.

- With the direct solution, approximately 1 of 4 changes folded.
- An angle step of 5 degrees alone still folded shapes near a flat angle.
- With a step of 1/4 of the distance to the flat angle: 37 folds in 4,000 changes (angles 2 to 178 degrees, side ratios up to 10).
- With 1/8: 7 folds. With 1/16: 0 folds. The solver uses 1/16.
- Random convex quadrilaterals: the direct solution differed from 400 small steps in 38 of 1,213 angle changes and 1 of 1,002 length changes.
  With steps of 5 degrees near 1/4 and length steps of 25 percent: 0 and 0.

A simple and reliable fold criterion for all sketches does not exist.
For a parallelogram, the middle of the diagonals is reliable. The random test now uses this criterion.

Limits:

- A large angle change in 200 linked lines can reach the calculation limit. The direct solution also reached it.
- The steps get half of the work limit. If they need more, the direct solution applies, and it can fold.
- A large change needs more time. A change from 2 to 170 degrees in 100 linked lines took 117 ms (direct: 40 ms).

### M7: times in a release build

| Case | Before | After |
|---|---|---|
| One picture, 2,000 point-to-line dimensions selected | 27 ms | 4.7 ms |
| One picture, 10,000 lines, tool Distance with a first point | 89 ms | 3.0 ms |

### SC-001 and SC-002, measured again

SC-001 is a pass: 26,117 dimensions added, 17,862 values changed, 5,995 refused, 27,743 drags.

| Variant of SC-002 | Dragged point | Mean | Worst |
|---|---|---|---|
| A | first | 1.12 ms | 2.63 ms |
| A | middle | 0.72 ms | 1.44 ms |
| A | last | 0.70 ms | 1.21 ms |
| B | first | 2.70 ms | 3.07 ms |
| B | middle | 3.44 ms | 4.27 ms |
| B | last | 2.99 ms | 3.63 ms |

### Pictures

The same temporary rasterizer made all pictures of `evidence/` again.

- 960 × 600: [open field](evidence/field-960x600.png), [constraint list](evidence/list-960x600.png)
- 1440 × 900: [open field](evidence/field-1440x900.png), [constraint list](evidence/list-1440x900.png)

At 960 × 600, the field of this angle covers a part of the bottom bar. The field stays usable.
The list is in the scroll area of the properties panel.
T017 stays open for the test of the user in a real window.

### Present tests with a new expected value

| Test | Change | Reason |
|---|---|---|
| `constraint_list::tests::a_circle_shows_the_value_and_the_state` | The tooltip has "Diameter Ø 6.00 mm", not "Radius 3.00 mm". | FR-016, M6 |
| `dimension_marks::tests::the_text_has_the_unit_the_sign_and_the_exact_value_in_the_tooltip` | The exact value has all its decimals, not 6. | FR-016, M6 |

### Correction after the examination of T018

In the constraint list, the focus alone applied the value of a dimension that is not satisfied. The geometry thus moved without a confirmation.
Now only Enter applies an unchanged value. The test `the_focus_alone_does_not_apply_a_value_that_is_not_satisfied` fails without the correction.

## Delivery (T017, 2026-12-29)

The delivered code is the code of commit `411de97`. The later commits change only documents.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `cargo clippy --workspace --all-targets --locked -- -D warnings` | Pass |
| `cargo test --workspace --locked` | 754 tests pass, 0 fail, 13 ignored |
| The 13 ignored tests in a release build | 13 pass, 0 fail |
| `scripts/third-party-licenses.sh --check` | Pass |

The user got the test version `sketchanova-039-test4`, build 0.1.0-20261228192944, and approved the merge on 2026-12-29.
The user did not report a result for each step of the quickstart. There are no screenshots of the real window.
The pictures in `evidence/` are offscreen pictures. Windows and Linux builds are not tested.
