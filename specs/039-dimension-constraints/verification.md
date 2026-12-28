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
