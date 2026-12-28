# Verification of specification 033

## Phase 1 — 2026-12-28

The test machine has an Apple M4 Max processor and macOS 27.3.1 (26C91).
The compiler was rustc 1.99.1 (58cf8f9c3).

### Time for one drag picture (T006)

```sh
cargo test --release -p sketchanova-sketch drag_picture -- --ignored --nocapture
```

The test uses a closed path of 100 lines.
It has 49 steps of 10 mm in each direction and two lines back to the start.
Each pair of adjacent lines has a Perpendicular constraint.
The target moves one corner from (250, 250) to (251, 250.5) mm.

The test uses one initial picture and then measures 100 pictures from the same initial geometry.
The time includes the search for active constraints, the drag and the checks in the solver.
It excludes the initial copy, the test assertions and the user interface.
After each picture, the test checks the target error and all 100 constraints.

| Dense solver | Mean (ms) | Median (ms) | 95th percentile (ms) | Maximum (ms) |
|---|---:|---:|---:|---:|
| Initial run | 15.662 | 15.732 | 16.170 | 22.066 |
| Final run | 3.336 | 3.137 | 4.543 | 6.863 |

The first run failed the 8 ms limit.
The solver now limits the gain to one if the tangent step can reach the target.
The step limit permits movement of the other points in the same step.
All 100 pictures in the final run took less than 8 ms.
The test checks the mean to reduce the effect of other processes on the machine.

### Implementation and limits

- The solver projects the cursor axes onto the null space with an orthogonal basis of the Jacobian rows.
  This avoids a full basis of the null space.
- The dense method met the limit after the change. The solver does not use `sparse.rs`.
- The limit is 400 free unknowns for one solve. The drag uses at most 96 steps.
  The local iteration cannot guarantee a global minimum for all sketches.
- The solver holds the curve when the user drags a point on it.
  For a circle or an arc, the radial direction gives the target on the full circle.
- The conflict check removes one constraint at a time.
  If coordinate classes force a line to zero length, the check tests the classes directly.
  A trial with one rule can otherwise give zero length at the initial position.
- Phase 2 must remove the temporary `allow(dead_code)` on the solver module.

### Source and tests

[Attribution](../../ATTRIBUTION.md) gives the source revision and the licence for each file.
The count uses physical Rust lines after `cargo fmt`, with comments, tests and blank lines.
The adapted matrix file has 250 lines. The adapted function `normal_equations` has 22 lines.
The other 1,310 lines include the new implementation of the SolidCraft methods, the tests and the module declarations.

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed with no warnings |
| `cargo test --workspace` | 592 passed, 0 failed, 6 ignored |
| Release test for the drag picture | 1 passed |

## Phase 2 — 2026-12-28

The machine and compiler were the same as in phase 1.
The comparison starts at `bb53faf`. Phase 2 took no more code from SolidCraft.
The Rust diff has 1,272 added lines and 258 removed lines, with tests and comments.

### Review corrections

- The final line length must be positive. The drag can reverse the direction of a line.
  The axis-parallel rectangle reached (8, 12) mm from (0, 0) mm.
  The tilted rectangle reached (2, 12) mm from (0, 0) mm within 0.000001 mm.
  Its opposite corner started at (1, 7) mm.
- A coordinate class accepts constants within 0.000001 mm.
  The solver preserves the positions of locked and projected points. It checks exact inputs separately.
- A coincident point can slide on the curve of its partner.
  If a temporary hold prevents all movement, the solver tries again without that hold.
- A full turn connects both coordinates of the two ends.
- Conflict names include the names of the parts from `ref_name`.
  The refusal test uses the same 100 lines and 100 Perpendicular constraints as T006.
  Three exact point positions force a nonperpendicular pair.
  The time includes the refusal and the search for the names by removal of one rule at a time.

### Release measurements

The times are in milliseconds. Each Join test measures one command.
The line test has 5,000 Horizontal constraints and gaps of 0.0004 mm along the lines.
Join checks the rules at each affected point. A move along a line can keep its direction without an iteration.
The chain test includes the first calculation of the coordinate classes in the control check.

| Test | Before phase 2 | After phase 2 | Limit |
|---|---:|---:|---:|
| Join of 5,000 arcs with small gaps | 17.356 | 13.541 | 3,000 |
| Join of 5,000 lines with active constraints | 12.804 | 39.543 | 3,000 |
| Join of 10,000 lines with 2,500 automatic profiles | 112.1 | 119.8 | 5,000 |
| Chain of 5,000 free points, check / move | 0.001 / 3.199 | 4.587 / 25.375 | — |
| Chain with a locked point, check / move | 0.201 / 2.357 | 4.101 / 6.979 | — |
| Open sketch with 10,000 selected elements, one picture | 21.6 | 27.8 | — |
| Refusal and conflict names | — | 261.312 | 1,000 |
| Drag picture, mean | 3.336 | 3.551 | 8 |

The final drag run had a median of 3.544 ms, a 95th percentile of 3.843 ms and a maximum of 4.108 ms.
An earlier run had a mean of 4.983 ms and a maximum of 18.835 ms.
The 8 ms check applies to the mean. Individual pictures can take more time.

```sh
cargo test --release -p sketchanova-sketch -- --ignored --nocapture --test-threads=1
cargo test --release -p sketchanova-sketch a_join_of_many -- --nocapture
cargo test --release -p sketchanova-ui-egui a_join_of_many -- --nocapture
cargo test --release -p sketchanova-ui-egui large_selection_time -- --ignored --nocapture
```

### Random tests and compatibility

- Seed 33 gave 10,000 rectangle drags. Each target was exact. Each opposite corner stayed in place.
- The same sequence then gave 10,000 sketches with new commands.
  The test includes locks, projected points, arcs, circles and coincident chains.
  All 9,166 accepted changes obeyed the rules. All 834 refusals preserved the geometry and the next ID.
- Before integration, the move and control code matched `a92a220`.
  The same 1,000 random unconstrained moves gave the same bit checksum before and after integration (16294126260827858407).
  The permanent test compares each coordinate bit with the operations from that revision on the same platform.
- A mixed selection uses the previous arc rules in a part without active constraints.
  Each constrained part has its own limit of 400 free unknowns.
- The page records satisfied rules before it updates the projections.
  A failed solution retries all supported rules of the affected part in order of priority.

### Changes to test expectations

- `a_point_at_the_new_position_does_not_stop_a_chain` became `inactive_links_do_not_move_or_lock_a_chain`.
  The two Coincident constraints start outside the tolerance. They cannot move or lock the other points.
- `a_circle_follows_each_step_of_a_join` now accepts a locked circle when a change to the arc permits the connection.
  The circle stays in place.
- `a_locked_circle_on_the_centre_permits_an_arc_edit_with_a_fixed_centre` now permits the edit after the circle moves away.
  The unsatisfied Coincident constraint has no effect.
- `the_conflict_names_only_the_two_rules_that_collapse_a_line` now checks the element name in place of each numeric constraint ID.
- No test in the user interface or the file format changed.

### Workspace checks

`cargo fmt --all --check` and `cargo clippy --workspace --all-targets -- -D warnings` passed.
Clippy used `target/lint` while `cargo test --workspace` used the default directory.
The workspace had 609 passed tests, no failures and eight ignored tests.
All four ignored sketch measurements passed separately in the release build.

## Phase 3 and tasks T017 and T018 — 2026-12-28

### Changes and checks

| Commit | Change |
|---|---|
| `f213e82` | Hold the point that Join keeps. Release the preferred hold before a change of radius. |
| `1539a62` | Reuse the draw tool for constraint picks, prompts and cancellation. |
| `aa296d8` | Apply each command to the selection. Update both catalogues. |
| `464e6b0` | Draw the symbols. Reuse the control point index for the constraint states. |
| `e72f610` | Show the state, highlight the other parts and delete a constraint. |
| `de32334` | Update the glossary, architecture, README and four earlier specifications. |
| `4b6f9a3` | Test each tool with pointer input. Move the symbols away from the length label. |
| `47105a4` | Check the command icon for each stored constraint kind. |

The Rust changes from `6bf49af` add 1,056 lines and remove 46 lines, including tests and comments.
This phase uses zero additional lines from SolidCraft. The licences, dependencies and attribution did not change.
Only `the_window_and_the_file_have_the_same_terms` changed its expected result.
The four new terms increase the count from 21 to 25. The test still compares each complete table.

The first Clippy check found a function after a test module. The function now comes before the tests.
An intermediate Join test reported an arc error when the kept point could not stay.
Join now gives the previous refusal in this case. It keeps the separate error for more than 400 unknowns.

| Final check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `CARGO_TARGET_DIR=target/lint cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 619 passed, 0 failed, 8 ignored |
| `CARGO_TARGET_DIR=target/rel cargo build --release -p sketchanova` | Passed |

The executable is `target/rel/release/sketchanova` in this worktree.
The build, Clippy and the workspace tests ran in parallel with separate target directories.

### Release measurements

The machine and the drag test are the same as in phase 1.
The four ignored sketch tests passed with `cargo test --release -p sketchanova-sketch -- --ignored --nocapture --test-threads=1`.
The first run overlapped the builds. The mean drag time was 4.751 ms and the maximum was 16.700 ms.
The next run started after the builds and tests stopped.

| Test | Time in ms |
|---|---:|
| Drag of 100 lines, mean | 3.611 |
| Median | 3.640 |
| 95th percentile | 3.827 |
| Maximum | 3.925 |
| Refusal with 100 lines | 266.985 |
| Join with 5,000 active constraints | 41.081 |
| Move of a chain of 5,000 points without a lock | 26.157 |
| Move of the same chain with a lock | 10.220 |

The release test `large_selection_time` also passed.
One picture with 10,000 selected lines took 7.4 ms with the sketch closed and 20.3 ms with the sketch open in the layer tree.
A selected profile with 10,000 edges took 17.1 ms.

### Screenshots and decisions

The temporary test used application frames and synthetic input as in specification 032.
To keep the window in the background, the test used an offscreen frame and a CPU rasterizer for the egui meshes.
No native window opened. No mouse input went to the desktop.
The PNG files show the application content at 1440 × 900 pixels. The native GPU can give different edge smoothing.
The temporary capture code is outside the commits.

I inspected these four pictures.

- [Rectangle](evidence/rectangle.png) shows Line 1 selected and the pointer over Line 2. The two directions have different symbols.
- [Perpendicular](evidence/perpendicular.png) shows the first line and the prompt for the second line.
- [Refusal](evidence/refusal.png) names both Horizontal constraints and the requested Perpendicular constraint.
- [Unsatisfied constraint](evidence/unsatisfied.png) shows the warning colour and the state in Properties.

The symbols use 20-point boxes on a 22-point grid. A full row uses the next free row.
If the visible area has no free position, the canvas omits the excess symbols.
The first picture showed the length label close to the horizontal symbol. The horizontal symbol now goes below the line.
The vertical symbol goes to the right. Each direction uses its part of the existing icon.
The pointer can move from an element to its symbol to read the tooltip. The symbol takes no clicks.
The delete step has the name "Delete Constraint". The row shows "Satisfied" for an active rule.
The independent review in T019 remains open.
